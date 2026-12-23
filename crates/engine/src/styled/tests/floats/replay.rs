use super::*;
use crate::{
    image::Images,
    paint::{PaintError, Painter, View},
};

#[test]
fn blockified_boxes_replay_at_both_widths_and_recover_after_cancel() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for width in [320, 1024] {
        let view = View {
            width,
            height: 80,
            scale: 1.,
            scroll: 0.,
            focus: None,
        };
        for side in ["left", "right"] {
            let mut draw = |role: &str| {
                let page = format!(
                    "<body style='margin:0;line-height:20px'>\
                    <a id=box href=go style='float:{side};display:{role};width:25%;height:40px;background:red'>A</a>\
                    <div style='background:blue'>B</div>"
                );
                let scene = render(&page, width as f64);
                let left = if side == "left" { 0 } else { width * 3 / 4 };
                assert_eq!(scene.anchors["box"], 0.);
                assert_eq!(scene.hit_test(left as f64, 0.), Some(0));
                assert_eq!(scene.hit_test((left + width / 4 - 1) as f64, 39.), Some(0));
                assert_eq!(scene.hit_test(left as f64, 40.), None);
                assert_eq!(
                    scene.runs[1].x,
                    if side == "left" {
                        (width / 4) as f64
                    } else {
                        0.
                    }
                );
                assert_eq!(
                    painter.render_with_cancel(&scene, &images, view, || true),
                    Err(PaintError::Cancelled)
                );
                let frame = painter.render(&scene, &images, view).unwrap();
                let at = 4 * (width * 10 + left + 30);
                assert_eq!(&frame[at..at + 4], &[255, 0, 0, 255]);
                (scene, frame)
            };
            for (reference, roles) in [
                (
                    "block",
                    &[
                        "inline",
                        "inline-block",
                        "table-row-group",
                        "table-column",
                        "table-column-group",
                        "table-header-group",
                        "table-footer-group",
                        "table-row",
                        "table-cell",
                        "table-caption",
                        "ruby-base",
                        "ruby-text",
                    ][..],
                ),
                ("table", &["inline-table"][..]),
                ("flex", &["inline-flex"][..]),
                ("grid", &["inline-grid"][..]),
            ] {
                let expected = draw(reference);
                for role in roles {
                    let actual = draw(role);
                    assert_eq!(actual.0, expected.0, "{side} {role}");
                    assert!(actual.1 == expected.1, "{side} {role}");
                }
            }
        }
    }
}

#[test]
fn inert_mdn_tiles_pack_four_across_on_every_repaint() {
    // Apply the reviewed colors directly. No script or page listener runs.
    let html = include_str!("../../../../../script/fixtures/mdn/useful-eventtarget.html");
    let mut doc = parse([html.as_bytes()], None).unwrap();
    let mut stack = vec![doc.root()];
    let mut tiles = Vec::new();
    while let Some(id) = stack.pop() {
        let node = doc.get(id).unwrap();
        if let NodeKind::Element { attributes, .. } = &node.kind
            && attributes.get("class").is_some_and(|c| c == "tile")
        {
            tiles.push(id);
        }
        stack.extend(node.children.iter().rev().copied());
    }
    assert_eq!(tiles.len(), 16);
    let mut painter = Painter::new().unwrap();
    let view = View {
        width: 320,
        height: 1616,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let colors = [
        ("white", [255; 4]),
        ("rgb(0,127,191)", [0, 127, 191, 255]),
        ("rgb(191,0,127)", [191, 0, 127, 255]),
        ("rgb(127,191,0)", [127, 191, 0, 255]),
    ];
    for (first, last) in [(0, 0), (1, 0), (1, 2), (3, 2), (0, 0), (0, 1)] {
        let mut expected = vec![255; 320 * 1616 * 4];
        for (n, color) in [(0, first), (15, last)] {
            let (css, bytes) = colors[color];
            doc.set_attribute(tiles[n], "style", &format!("background-color:{css}"))
                .unwrap();
            for y in 0..100 {
                for x in 0..76 {
                    let at = 4 * ((8 + 100 * (n / 4) + y) * 320 + 8 + 76 * (n % 4) + x);
                    expected[at..at + 4].copy_from_slice(&bytes);
                }
            }
        }
        let styles = crate::css::compute(&doc, &|_| None);
        let scene = layout(&doc, &styles, 320., &painter.line_measure());
        assert!(scene.runs.is_empty());
        let frame = painter.render(&scene, &Images::default(), view).unwrap();
        assert!(frame == expected, "first {first}, last {last}");
    }
}
