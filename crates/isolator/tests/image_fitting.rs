//! Use one real bitmap and compare complete clipped replies before
//! checking crop pixels against a full-size rendering of the source.
#![cfg(feature = "embedded")]

use protocol::{Operation, PageFrame, PageRequest, Resource, Window, render::Mode};

fn frame(markup: &str, mask: u8, offset: u32) -> PageFrame {
    let window = Window {
        width: 120,
        height: 80,
        offset,
    };
    let id = Operation::new(1, 1, 8).unwrap();
    let sheet = "body{margin:0}img{display:block;width:80px;height:80px;background:black}";
    let png = include_bytes!("../../../tests/fixtures/pattern.png");
    let request = PageRequest {
        window,
        html: format!("<!doctype html><link rel=stylesheet href=sheet>{markup}").into_bytes(),
        style_blocks: mask,
        resources: [
            ("sheet".into(), Resource::Sheet(sheet.into())),
            ("p".into(), Resource::Image(png.to_vec())),
        ]
        .into(),
    };
    let mut packet = Vec::new();
    request.write(&mut packet, id).unwrap();
    let mut native = Vec::new();
    protocol::render::serve(Mode::Page, id, &packet[..], &mut native).unwrap();
    let guest = isolator::serve(8, id.ids(), &packet).unwrap();
    assert!(native == guest, "mask {mask}, offset {offset}");
    PageFrame::read(&guest[..], id, window).unwrap()
}

#[test]
fn style_policy_controls_crop_without_changing_links() {
    let html = "<style>img{object-fit:contain}</style>\
       <a href=photo><img src=p style='object-fit:cover;object-position:right'></a>";
    let full = frame("<img src=p style='width:120px;height:60px'>", 0, 0);
    for mask in 0..4 {
        let page = frame(html, mask, 0);
        let band = frame(html, mask, 20);
        assert_eq!(page.content_height, 80);
        assert!(band.rgba[..60 * 120 * 4] == page.rgba[20 * 120 * 4..]);
        for y in 0..80 {
            for x in 0..80 {
                let src = match mask {
                    0 | 1 => Some((60. + x as f64 * 0.75 + 0.375, (y as f64 + 0.5) * 0.75)),
                    2 if !(20..60).contains(&y) => None,
                    2 => Some(((x as f64 + 0.5) * 1.5, (y as f64 - 19.5) * 1.5)),
                    _ => Some(((x as f64 + 0.5) * 1.5, (y as f64 + 0.5) * 0.75)),
                };
                let at = 4 * (y * 120 + x);
                let got = &page.rgba[at..at + 4];
                // Scaling mixes neighbors, so each channel lies between the
                // extremes of the source cells around the sample.
                let Some((u, v)) = src else {
                    assert_eq!(got, [0, 0, 0, 255], "mask {mask} at {x},{y}");
                    continue;
                };
                let near = |at: f64, count: usize| {
                    (at - 1.5).max(0.) as usize..=((at + 1.5) as usize).min(count - 1)
                };
                for c in 0..3 {
                    let cells = near(v, 60)
                        .flat_map(|j| near(u, 120).map(move |i| 4 * (j * 120 + i) + c))
                        .map(|at| full.rgba[at]);
                    let (low, high) = cells.fold((255, 0), |(l, h), n| (n.min(l), n.max(h)));
                    let (low, high) = (low.saturating_sub(2), high.saturating_add(2));
                    assert!((low..=high).contains(&got[c]), "mask {mask} at {x},{y}");
                }
            }
        }
        assert_eq!(page.hit_test(0, 0), Some("photo"));
        assert_eq!(page.hit_test(79, 79), Some("photo"));
        assert_eq!(page.hit_test(80, 79), None);
        assert_eq!(band.hit_test(79, 60), None);
    }
}

#[test]
fn reserved_shape_and_intrinsic_shape_control_the_next_link() {
    for (source, ratio, top) in [
        ("p", "1", 60),
        ("p", "auto 1", 30),
        ("absent", "auto 1", 60),
    ] {
        let html = format!(
            "<a href=photo><img src={source} style='width:60px;height:auto;\
            aspect-ratio:{ratio};object-fit:cover'></a>\
            <a href=next style='display:block;background:red;height:10px'></a>"
        );
        let page = frame(&html, 0, 0);
        assert_eq!(page.hit_test(5, top - 1), Some("photo"));
        assert_eq!(page.hit_test(5, top), Some("next"));
        let band = frame(&html, 0, 12);
        assert_eq!(band.hit_test(5, top - 12), Some("next"));
        assert_eq!(band.hit_test(5, top - 2), None);
    }
}

#[test]
fn calculated_picture_sizes_and_gutters_move_hits_with_the_bitmap() {
    let markup = "<style>img{width:calc(100% - 20px)}</style>\
        <a href=photo><img src=p style='height:calc(40px + 5px)'></a>";
    for mask in 0..4 {
        let width = if mask & 1 == 0 { 100 } else { 80 };
        let height = if mask & 2 == 0 { 45 } else { 80 };
        let expected = frame(
            &format!("<a href=photo><img src=p style='width:{width}px;height:{height}px'></a>"),
            0,
            0,
        );
        let full = frame(markup, mask, 0);
        assert!(full.rgba == expected.rgba);
        assert_eq!(full.content_height, u32::from(height));
        assert_eq!(full.hit_test(width - 1, height - 1), Some("photo"));
        assert_eq!(full.hit_test(width, height - 1), None);
        let band = frame(markup, mask, 12);
        assert_eq!(band.hit_test(width - 1, height - 12), None);
        assert!(band.rgba[..68 * 120 * 4] == full.rgba[12 * 120 * 4..]);
    }
}

#[test]
fn responsive_images_keep_clamped_hits_under_both_style_policies() {
    let html = "<style>img{width:min(100% - 12px, 100px)}</style>\
        <a href=photo><img src=p style='height:clamp(40px,25%,55px)'></a>";
    // A definite height lets the child resolve its middle percentage.
    let html = format!("<div style='height:200px'>{html}</div>");
    for mask in 0..4 {
        let w = if mask & 1 == 0 { 100 } else { 80 };
        let h = if mask & 2 == 0 { 50 } else { 80 };
        let full = frame(&html, mask, 0);
        let expected = frame(
            &format!("<a href=photo><img src=p style='width:{w}px;height:{h}px'></a>"),
            0,
            0,
        );
        assert!(full.rgba == expected.rgba);
        assert_eq!(full.hit_test(w - 1, h - 1), Some("photo"));
        assert_eq!(full.hit_test(w, h - 1), None);
        let band = frame(&html, mask, 12);
        assert_eq!(band.hit_test(w - 1, h - 12), None);
        assert!(band.rgba[..68 * 120 * 4] == full.rgba[12 * 120 * 4..]);
    }
}
