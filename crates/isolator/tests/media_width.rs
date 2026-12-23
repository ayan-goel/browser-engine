//! Compare independent operations at the breakpoint and its two neighbors.
#![cfg(feature = "embedded")]

use protocol::{
    Discovery, Operation, PageFrame, PageRequest, PageScan, Phase, RasterFrame, RasterRequest,
    References, Reply, Request, Resource, Window, render::Mode,
};

const HTML: &[u8] = b"<link rel=stylesheet href=base><link rel=stylesheet href=skip media=print>\
    <style>@media (max-width:64px){a{background:red}#full{display:none}}</style>\
    <a href=read style='height:9px'></a>\
    <img width=4 height=3 id=full src=full.gif><img width=4 height=3 id=small src=small.gif>\
    <img hidden src=hidden.gif>";
const CSS: &str = "body{margin:0}a{display:block;height:6px;width:16px;background:blue}\
    img{display:block}#small{display:none}\
    @media screen and (min-width:64px){a{width:32px}}\
    @media (max-width:64px){#small{display:block}}";
const GIF: &[u8] = include_bytes!("../../../tests/fixtures/pattern.gif");

fn id(mode: u32) -> Operation {
    Operation::new(1, 1, u64::from(mode)).unwrap()
}

fn compare(mode: Mode, wire: u32, bytes: &[u8]) -> Vec<u8> {
    let guest = isolator::serve(wire, id(wire).ids(), bytes).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(mode, id(wire), bytes, &mut native).unwrap();
    assert!(guest == native, "mode {wire}");
    guest
}

#[path = "media_width/legacy.rs"]
mod legacy;

fn scan(request: &PageRequest, phase: Phase) -> Vec<String> {
    let (mode, wire) = match phase {
        Phase::Sheets => (Mode::PageSheets, 6),
        Phase::Images => (Mode::PageImages, 7),
    };
    let mut input = Vec::new();
    PageScan {
        request: request.clone(),
        phase,
    }
    .write(&mut input, id(wire))
    .unwrap();
    let reply = compare(mode, wire, &input);
    PageScan::read_names(&reply[..], id(wire), phase)
        .unwrap()
        .names
}

fn paint(request: &PageRequest) -> PageFrame {
    let mut input = Vec::new();
    request.write(&mut input, id(8)).unwrap();
    let reply = compare(Mode::Page, 8, &input);
    PageFrame::read(&reply[..], id(8), request.window).unwrap()
}

#[test]
fn sheet_and_image_discovery_match_link_geometry_and_scrolled_pixels() {
    for width in [63, 64, 65] {
        for mask in 0..4 {
            let mut request = PageRequest {
                window: Window {
                    width,
                    height: 18,
                    offset: 0,
                },
                style_blocks: mask,
                html: HTML.to_vec(),
                resources: Default::default(),
            };
            assert_eq!(scan(&request, Phase::Sheets), ["base"]);
            request
                .resources
                .insert("base".into(), Resource::Sheet(CSS.into()));
            // Exactly 64 px satisfies both inclusive conditions. Disabling
            // the style element exposes both images in DOM order.
            let compact = width <= 64 && mask & 1 == 0;
            let names: &[&str] = match (width <= 64, compact) {
                (_, true) => &["small.gif"],
                (true, false) => &["full.gif", "small.gif"],
                (false, false) => &["full.gif"],
            };
            assert_eq!(scan(&request, Phase::Images), names);
            for name in names {
                request
                    .resources
                    .insert((*name).into(), Resource::Image(GIF.to_vec()));
            }
            let page = paint(&request);
            if mask == 0 {
                legacy::check(&request, names, &page);
            }
            let right = if width >= 64 { 32 } else { 16 };
            let bottom = if mask & 2 == 0 { 9 } else { 6 };
            let color = if compact {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            };
            request.window.offset = 3;
            let band = paint(&request);
            assert_eq!(
                page.content_height,
                u32::from(bottom) + 3 * names.len() as u32
            );
            assert_eq!(page.content_height, band.content_height);
            for y in 0..18 {
                for x in 0..width {
                    let hit = (x < right && y < bottom).then_some("read");
                    let at = 4 * usize::from(y * width + x);
                    let ink = &page.rgba[at..at + 4];
                    assert_eq!(page.hit_test(x, y), hit);
                    // The 4 × 3 fixture rotates RGB and transparent
                    // one step per row. Transparency shows the white canvas.
                    let expected = if hit.is_some() {
                        color
                    } else if y >= bottom && u32::from(y) < page.content_height && x < 4 {
                        let palette = [
                            [255, 0, 0, 255],
                            [0, 255, 0, 255],
                            [0, 0, 255, 255],
                            [255; 4],
                        ];
                        palette[usize::from((x + (y - bottom) % 3) % 4)]
                    } else {
                        [255; 4]
                    };
                    assert_eq!(ink, expected, "mask {mask} at {x},{y}, width {width}");
                    if y >= 3 {
                        let pos = at - 12 * usize::from(width);
                        assert_eq!(ink, &band.rgba[pos..pos + 4]);
                        assert_eq!(band.hit_test(x, y - 3), hit);
                    }
                }
            }
        }
    }
}

#[test]
fn resizing_a_retained_packet_never_substitutes_an_old_image_name() {
    let mut request = PageRequest {
        window: Window {
            width: 63,
            height: 18,
            offset: 0,
        },
        style_blocks: 0,
        html: HTML.to_vec(),
        resources: [("base".into(), Resource::Sheet(CSS.into()))].into(),
    };
    let first = scan(&request, Phase::Images);
    assert_eq!(first, ["small.gif"]);
    request
        .resources
        .insert(first[0].clone(), Resource::Image(GIF.to_vec()));
    let before = paint(&request);

    // Resizing the session's retained packet can reveal an image that
    // was absent on initial discovery. A raster has no lookup authority.
    request.window.width = 65;
    let missing = paint(&request);
    let row = 65 * 9 * 4;
    assert_eq!(&missing.rgba[row..row + 4], [255; 4]);
    assert_eq!(missing.hit_test(31, 8), Some("read"));
    request.window.width = 63;
    assert!(paint(&request) == before);

    request.resources.remove("small.gif");
    request.window.width = 65;
    let next = scan(&request, Phase::Images);
    assert_eq!(next, ["full.gif"]);
    request
        .resources
        .insert(next[0].clone(), Resource::Image(GIF.to_vec()));
    let supplied = paint(&request);
    assert_eq!(&supplied.rgba[row..row + 4], [255, 0, 0, 255]);
}
