use engine::{
    css, html,
    image::Images,
    layout::{Rect, Scene},
    paint::{PaintError, Painter, View},
    styled,
};

fn layout(page: &str) -> Scene {
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    // A fixed advance makes the focus rectangle independent of font metrics.
    styled::layout(&doc, &styles, 32., &|_, _| 12.)
}

fn view(scroll: f64) -> View {
    View {
        width: 64,
        height: 32,
        scale: 2.,
        scroll,
        focus: None,
    }
}

#[test]
fn sticky_flow_matrix() {
    // The section spans rows 8..32. Its four-pixel header can move
    // to row 28 in document space before the parent forces it up.
    let cases = [
        ("", 0., 8.),
        ("", 4.5, 3.5),
        ("", 5., 3.),
        ("", 5.5, 3.),
        ("", 12.5, 3.),
        ("", 25., 3.),
        ("", 25.5, 2.5),
        ("", 28., 0.),
        ("", 30.5, -2.5),
        ("", 32., -4.),
        ("top:0", 11., 0.),
        ("top:-1px", 12., -1.),
        ("top:2.5PX", 12., 2.5),
        ("top:.5em", 12., 5.),
        ("top:.5rem", 12., 6.),
        ("top:inherit", 12., 4.),
        ("top:10px", 0., 10.),
        ("top:30px", 20., 8.),
        ("top:8px!important;top:0", 12., 8.),
        ("top:auto", 10., -2.),
        ("top:initial", 10., -2.),
        ("top:unset", 10., -2.),
        ("top:revert", 10., -2.),
        ("top:revert-layer", 10., -2.),
        ("top:10%", 12., 3.),
        ("top:0 1px", 12., 3.),
        ("top:1", 12., 3.),
        ("top:1e999px", 12., 3.),
        ("position:static", 10., -2.),
        ("position:unset", 10., -2.),
        (r"position:static;position:\73 ticky", 12., 3.),
        ("position:sticky fixed", 12., 3.),
    ];
    assert_eq!(cases.len(), 32);
    let mut failures = vec![];
    let mut painter = Painter::new().unwrap();
    for (extra, scroll, y) in cases {
        let page = format!(
            "<!doctype html><style>html{{font-size:12px}}body{{margin:0}}section{{top:4px}}a{{display:block}}\
             #head{{position:sticky;top:3px;background:blue;height:4px;font-size:10px}}\
             #rest{{height:20px;background:red}}</style><div style='height:8px'></div>\
             <section><a id=head href=first style='{extra}'></a><a id=rest href=second></a>\
             </section><div style='height:100px'></div>"
        );
        let scene = layout(&page);
        assert_eq!(scene.height, 132.);
        assert_eq!(scene.links, ["first", "second"]);
        assert_eq!(scene.anchors["rest"], 12.);
        let pixels = painter
            .render(&scene, &Images::default(), view(scroll))
            .unwrap();
        for (row, line) in pixels.as_chunks::<{ 64 * 4 }>().0.iter().enumerate() {
            let point = (row as f64 + 0.5) / 2.;
            let (color, hit) = if (y..y + 4.).contains(&point) {
                ([0, 0, 255, 255], Some(0))
            } else if (12.0..32.).contains(&(point + scroll)) {
                ([255, 0, 0, 255], Some(1))
            } else {
                ([255; 4], None)
            };
            if !line.as_chunks::<4>().0.iter().all(|pixel| *pixel == color)
                || scene.hit_test_scrolled(1., point, scroll) != hit
            {
                failures.push((extra, scroll, row));
                break;
            }
        }
    }
    eprintln!(
        "sticky flow: {}/32 matched, {} failed, 0 skipped",
        32 - failures.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn stacked_siblings_keep_source_focus_order_and_block_hits() {
    for (level, winner, color) in [
        ("auto", Some(2), [255, 0, 0, 255]),
        ("2", Some(1), [0, 0, 255, 255]),
        ("1", Some(2), [255, 0, 0, 255]),
        ("2;z-index:1.5", Some(1), [0, 0, 255, 255]),
        ("2;z-index:unset", Some(2), [255, 0, 0, 255]),
    ] {
        let scene = layout(&format!(
            "<style>body{{margin:0}}a{{display:block;height:8px;position:sticky;top:0}}\
             </style><a href=f style='position:fixed;width:8px;background:green;z-index:3'></a>\
             <a href=b style='background:blue;z-index:{level}'></a>\
             <a href=r style='background:red;z-index:1'></a>\
             <div style='position:sticky;top:0;width:4px;height:8px;z-index:4'></div>\
             <div style='height:100px'></div>"
        ));
        assert_eq!(scene.links, ["f", "b", "r"]);
        assert_eq!(scene.link_scroll_target(0), None);
        assert_eq!(scene.link_bounds(2).unwrap().y, 8.);
        assert_eq!(scene.hit_test_scrolled(3.5, 0., 20.5), None);
        assert_eq!(scene.hit_test_scrolled(4., 0., 20.5), Some(0));
        assert_eq!(scene.hit_test_scrolled(8., 0., 20.5), winner);
        assert_eq!(scene.hit_test_scrolled(8., 8., 20.5), None);
        let frame = Painter::new()
            .unwrap()
            .render(&scene, &Images::default(), view(20.5))
            .unwrap();
        assert_eq!(&frame[0..4], &[0, 128, 0, 255]);
        assert_eq!(&frame[64..68], &color);
    }
}

#[test]
fn clipped_focused_text_tracks_the_header_and_replays_after_cancel() {
    let mut scene = layout(
        "<body style='margin:0'><div style='height:5px'></div>\
        <header style='position:sticky;top:1.5px;font-size:8px;line-height:10px'>\
        <a href=go>Go</a></header><div style='height:100px'></div>",
    );
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for item in scene.items.iter_mut().filter(|i| i.link == Some(0)) {
        item.clip = Some(Rect {
            x: 2.,
            y: 6.,
            width: 7.,
            height: 8.,
        });
    }
    assert_eq!(scene.link_bounds(0).unwrap().y, 6.);
    let mut reference = None;
    for scroll in [3.5, 24.5, 74.25, 3.5] {
        let v = View {
            focus: Some(0),
            ..view(scroll)
        };
        let mut visits = 0;
        assert_eq!(
            painter.render_with_cancel(&scene, &images, v, || {
                visits += 1;
                visits == 3
            }),
            Err(PaintError::Cancelled)
        );
        let frame = painter.render(&scene, &images, v).unwrap();
        assert_ne!(
            frame,
            painter.render(&scene, &images, view(scroll)).unwrap()
        );
        if let Some(first) = &reference {
            assert!(&frame == first);
        }
        for (i, pixel) in frame.as_chunks::<4>().0.iter().enumerate() {
            let x = (i % 64) as f64 / 2. + 0.25;
            let y = (i / 64) as f64 / 2. + 0.25;
            let inside = (2.0..9.).contains(&x) && (2.5..10.5).contains(&y);
            assert_eq!(*pixel != [255; 4], inside);
            assert_eq!(scene.hit_test_scrolled(x, y, scroll), inside.then_some(0));
        }
        reference = Some(frame);
    }
}

#[path = "sticky_flow/edges.rs"]
mod edges;
