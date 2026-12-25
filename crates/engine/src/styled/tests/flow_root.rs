use super::*;
use crate::{
    image::Images,
    paint::{PaintError, Painter, View},
};

#[test]
fn child_margins_stay_inside_but_outer_margins_adjoin_siblings() {
    let page = "<body style='margin:0'>\
        <div style='height:4px;margin-bottom:9px'></div>\
        <a id=box href=next style='display:none;display:flow-root;width:50%;margin:6px 0 12px'>\
        <section style='display:contents'>\
        <div id=first style='height:10px;margin:7px 0 8px'></div>\
        <div id=last style='height:4px;margin:-3px 0 11px'></div></section></a>\
        <div id=after style='height:1px;margin-top:-2px'></div>";
    for width in [320., 1024.] {
        let scene = render(page, width);
        // The two outer gaps are 9 and 10. The inner gap is 8 minus 3.
        assert_eq!(scene.anchors["box"], 13.);
        assert_eq!(scene.anchors["first"], 20.);
        assert_eq!(scene.anchors["last"], 35.);
        assert_eq!(scene.anchors["after"], 60.);
        assert_eq!(scene.height, 61.);
        assert_eq!(scene.hit_test(0., 12.), None);
        assert_eq!(scene.hit_test(0., 13.), Some(0));
        assert_eq!(scene.hit_test(width / 2. - 1., 49.), Some(0));
        assert_eq!(scene.hit_test(width / 2., 49.), None);
        assert_eq!(scene.hit_test(0., 50.), None);
    }
}

#[test]
fn empty_flow_root_keeps_two_gaps_even_without_a_marker() {
    for (mode, y) in [
        ("block", 11.),
        ("flow-root", 20.),
        ("list-item flow-root", 20.),
    ] {
        let page = format!(
            "<body style='margin:0'>\
             <div style='height:1px;margin-bottom:8px'></div>\
             <div id=empty style='display:{mode};margin:9px 0 10px;list-style-type:none'> </div>\
             <div id=after style='margin-top:4px;height:1px'></div>"
        );
        let scene = render(&page, 320.);
        assert_eq!(scene.anchors["empty"], 10., "{mode}");
        assert_eq!(scene.anchors["after"], y, "{mode}");
    }
}

#[test]
fn signed_empty_chain_keeps_both_extremes_until_the_next_box() {
    let page = "<body style='margin:0'>\
        <div style='height:10px;margin-bottom:11px'></div>\
        <div style='margin:-7px 0 4px;height:0'></div>\
        <div style='margin:-2px 0 6px'><span hidden>hidden</span></div>\
        <div id=end style='height:2px;margin-top:8px'></div>";
    let scene = render(page, 320.);
    assert_eq!(scene.anchors["end"], 14.);
    assert_eq!(scene.height, 16.);
}

#[test]
fn nested_contexts_keep_fixed_overflow_and_resume_the_list() {
    let page = "<style>body,ol{margin:0;line-height:20px}li{display:flow-root list-item}</style>\
        <ol start=3><li></li><li style='list-style-type:none'></li><li style='height:8px'>\
        <ol style='display:flow-root;margin:6px 0'><li>nested</li></ol></li>\
        <li id=last>last</li></ol>";
    let scene = render(page, 320.);
    assert_eq!(
        scene
            .runs
            .iter()
            .map(|r| (r.text.as_str(), r.y))
            .collect::<Vec<_>>(),
        [
            ("3.", 0.),
            ("5.", 20.),
            ("1.", 26.),
            ("nested", 26.),
            ("6.", 28.),
            ("last", 28.)
        ]
    );
    assert_eq!(scene.anchors["last"], 28.);
    assert_eq!(scene.height, 52.);
}

#[test]
fn every_spelling_preserves_geometry_marker_pixels_and_cancellation() {
    let groups: [(&str, &[&str]); 2] = [
        ("flow-root", &["block flow-root", "flow-root block"]),
        (
            "flow-root list-item",
            &[
                "list-item flow-root",
                "flow-root block list-item",
                "block flow-root list-item",
                "flow-root list-item block",
                "block list-item flow-root",
                "list-item block flow-root",
                "list-item flow-root block",
            ],
        ),
    ];
    for width in [320, 1024] {
        let draw = |value| {
            let page = format!(
                "<body style='margin:0;line-height:20px'>A\
                <a id=link href=next style='display:none;display:{value};width:50%;\
                margin-left:48px;color:red;background:blue'>\
                <div style='margin:6px 0 7px;height:10px'></div></a>B"
            );
            let scene = render(&page, width as f64);
            let view = View {
                width,
                height: 80,
                scroll: 0.,
                scale: 1.,
                focus: None,
            };
            let images = Images::default();
            let mut painter = Painter::new().unwrap();
            let pixels = painter.render(&scene, &images, view).unwrap();
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view, || true)
                    .unwrap_err(),
                PaintError::Cancelled
            );
            (scene, pixels)
        };
        for (mode, aliases) in groups {
            let (scene, pixels) = draw(mode);
            assert_eq!(scene.anchors["link"], 20.);
            assert_eq!(scene.runs.last().unwrap().y, 43.);
            assert_eq!(
                scene.hit_test(30., 20.),
                (mode == "flow-root list-item").then_some(0)
            );
            assert_eq!(scene.hit_test(40., 20.), None);
            assert_eq!(scene.hit_test(48., 42.), Some(0));
            let end = (42 * width + 48 + width / 2) * 4;
            assert_eq!(
                &pixels[end - 4..end + 4],
                [0, 0, 255, 255, 255, 255, 255, 255]
            );
            let ink = pixels
                .as_chunks::<4>()
                .0
                .iter()
                .enumerate()
                .any(|(i, p)| i % width < 40 && p[0] == 255 && p[1] < 200);
            assert_eq!(ink, mode == "flow-root list-item");
            for alias in aliases {
                let (other, frame) = draw(alias);
                assert_eq!(other, scene, "{alias}");
                assert!(frame == pixels, "{alias}");
            }
        }
    }
}

#[test]
fn replaced_flow_root_keeps_its_marker_and_link_on_arrival() {
    let page = b"<body style='margin:0;line-height:20px'><ol style='margin:0'>\
        <a href=next><img id=x style='display:none;display:list-item flow-root' width=40 height=24 alt=alt></a></ol>";
    let doc = parse([page.as_slice()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for loaded in [false, true] {
        let scene = with_images(&doc, &styles, 320., &|s, _| s.len() as f64 * 10., &|_| {
            loaded.then_some(Picture {
                index: 0,
                width: 40,
                height: 24,
            })
        });
        assert_eq!(scene.height, 24.);
        assert_eq!(scene.anchors["x"], 0.);
        assert_eq!(scene.runs[0].text, "1.");
        assert_eq!(scene.hit_test(12., 0.), Some(0));
        assert_eq!(scene.hit_test(32., 0.), None);
        assert_eq!(scene.hit_test(79., 23.), Some(0));
        assert_eq!(scene.hit_test(80., 23.), None);
        assert_eq!(scene.runs.len(), if loaded { 1 } else { 2 });
        assert_eq!(
            scene
                .items
                .iter()
                .any(|item| matches!(item.paint, Paint::Image { .. })),
            loaded
        );
    }
}

#[test]
fn zero_height_flow_root_and_vertical_edges_separate_empty_gaps() {
    for (style, extra) in [
        ("height:0;display:flow-root", 0.),
        ("height:1px", 1.),
        ("padding-top:2px", 2.),
        ("border-bottom-width:3px;border-bottom-style:solid", 3.),
    ] {
        let html = format!(
            "<body style='margin:0'>\
             <div style='margin:4px 0 6px;{style}'></div>\
             <div id=end style='height:1px'></div>"
        );
        let scene = render(&html, 320.);
        assert_eq!(scene.anchors["end"], 10. + extra, "{style}");
    }
}

#[test]
fn document_flow_root_retains_a_break_and_contains_an_empty_sibling_chain() {
    let page = "<html id=root style='display:none;display:flow-root;margin:4px 0'>\
        <body style='display:contents'>\
        <div style='margin:8px 0 9px'></div>\
        <br id=break style='display:flow-root;line-height:10px;margin-top:6px'>\
        <div id=after style='height:1px'></div></body></html>";
    let scene = render(page, 320.);
    assert_eq!(scene.anchors["root"], 4.);
    assert_eq!(scene.anchors["break"], 13.);
    assert_eq!(scene.anchors["after"], 23.);
    assert_eq!(scene.height, 28.);
}
