//! Separate frames of one page must join as if they were a single painting.
use protocol::render::{self, Mode};
use protocol::{Operation, PageFrame, PageRequest, RasterFrame, RasterRequest, Resource, Window};
use std::collections::BTreeMap;

const COLOR: &[u8] = include_bytes!("../../../tests/fixtures/color.html");

fn id() -> Operation {
    Operation::new(1, 2, 3).unwrap()
}

fn resources() -> BTreeMap<String, Resource> {
    let css = include_str!("../../../tests/fixtures/color.css");
    let png = include_bytes!("../../../tests/fixtures/pattern.png");
    [
        ("./color.css".into(), Resource::Sheet(css.into())),
        ("pattern.png".into(), Resource::Image(png.to_vec())),
    ]
    .into()
}

// Fractional heights put edges and baselines on half pixels at different
// document positions. The absolute rows exceed any single frame.
fn fractions() -> Vec<u8> {
    let mut html = String::from(
        "<style>body{margin:.3px}p{margin:.1px 0;padding:.35px;font-size:13.7px;\
         line-height:17.45px;border:.5px solid #a40}a{background:#cde;padding:3.15px}</style>",
    );
    for n in 0..220 {
        html += &format!("<p>Row {n} with <a href='row-{n}'>link {n}</a> and <em>text</em></p>");
    }
    html.into_bytes()
}

fn page(html: &[u8], height: u16, offset: u32) -> PageFrame {
    let window = Window {
        width: 700,
        height,
        offset,
    };
    let request = PageRequest {
        style_blocks: 0,
        window,
        html: html.to_vec(),
        resources: resources(),
    };
    let (mut input, mut output) = (Vec::new(), Vec::new());
    request.write(&mut input, id()).unwrap();
    render::serve(Mode::Page, id(), &input[..], &mut output).unwrap();
    PageFrame::read(&output[..], id(), window).unwrap()
}

fn joins(html: &[u8]) -> PageFrame {
    let whole = page(html, 2048, 1900);
    let row = 700 * 4;
    let mut at = 0;
    // Uneven heights place boundaries inside glyphs, borders and images.
    for height in [1, 2, 37, 211, 640, 5, 800, 352] {
        let part = page(html, height, 1900 + at as u32);
        assert_eq!(part.content_height, whole.content_height);
        let end = at + usize::from(height);
        assert!(
            part.rgba == whole.rgba[at * row..end * row],
            "pixels at {at}"
        );
        for y in 0..height {
            for x in (0..700).step_by(3) {
                assert_eq!(
                    part.hit_test(x, y),
                    whole.hit_test(x, at as u16 + y),
                    "hit at {x}, {}",
                    at + usize::from(y)
                );
            }
        }
        at = end;
    }
    assert_eq!(at, 2048);
    whole
}

#[test]
fn frames_share_pixels_and_links_across_every_boundary() {
    let whole = joins(&fractions());
    assert!(whole.hits.len() > 50);
    assert!(whole.content_height > 3948);
}

#[test]
fn the_first_frame_matches_v2_pixels_and_links() {
    let request = RasterRequest {
        width: 700,
        height: 1800,
        html: COLOR.to_vec(),
        resources: resources(),
    };
    let (mut input, mut output) = (Vec::new(), Vec::new());
    request.write(&mut input, id()).unwrap();
    render::serve(Mode::Raster, id(), &input[..], &mut output).unwrap();
    let old = RasterFrame::read(&output[..], id(), 700, 1800).unwrap();
    let new = page(COLOR, 1800, 0);
    assert!(old.rgba == new.rgba);
    assert_eq!(new.title, "The color of a pixel");
    // Fewer inert records must not change the answer at any pixel.
    assert!(new.hits.len() < old.hits.len());
    for y in 0..1800 {
        for x in 0..700 {
            assert_eq!(old.hit_test(x, y), new.hit_test(x, y));
        }
    }
}

#[test]
fn an_offset_past_the_end_reports_the_true_height() {
    let end = page(COLOR, 100, 1 << 20);
    assert_eq!(end.content_height, page(COLOR, 100, 0).content_height);
    // The page's root is colored, and its background has no end (ADR 249).
    let (pixels, _) = end.rgba.as_chunks::<4>();
    assert!(pixels.iter().all(|&p| p == [0xf7, 0xf4, 0xec, 255]) && end.hits.is_empty());
    let plain = page(b"<p>short", 100, 1 << 20);
    assert!(plain.rgba.iter().all(|&b| b == 255) && plain.hits.is_empty());
}

#[test]
fn an_inert_cover_still_blocks_the_link_beneath_it() {
    // Negative margin draws the second block over the first link's box.
    let html = b"<body style='margin:0'><a href='under' style='display:block;height:40px;\
        background:#eee'></a><div style='margin-top:-20px;height:20px;background:#333'></div>";
    let frame = page(html, 100, 0);
    assert_eq!(frame.hit_test(5, 10), Some("under"));
    assert_eq!(frame.hit_test(5, 30), None);
}
