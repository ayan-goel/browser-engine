use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

fn positions(scene: &Scene) -> Vec<(&str, f64, f64)> {
    scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect()
}

#[test]
fn nested_prefix_uses_deepest_box_and_source_links_and_color() {
    let page = "<body style='margin:0;line-height:20px;color:red'>before\
        <a href=one style='display:contents;color:red'>\
        <div style='display:run-in;padding-left:10%' id=first>A</div></a>\
        <!--skip--><div hidden>omit</div><script>omit</script>\
        <a href=two style='display:block;color:blue;padding:2px'>\
        <section style='display:contents'><div style='display:run-in'>B</div>\
        <div style='width:100px;padding:3px'>C</div></section></a>";
    let scene = render(page, 320.);
    assert_eq!(scene.links, ["one", "two"]);
    assert_eq!(scene.anchors["first"], 25.);
    assert_eq!(scene.height, 50.);
    assert_eq!(
        positions(&scene),
        [("before", 0., 0.), ("A", 15., 25.), ("BC", 25., 25.)]
    );
    assert_eq!(scene.hit_test(4., 25.), Some(1));
    assert_eq!(scene.hit_test(5., 25.), Some(0));
    assert_eq!(scene.hit_test(24., 25.), Some(0));
    assert_eq!(scene.hit_test(25., 25.), Some(1));
    assert!(scene.items.iter().any(|i| matches!(
        i.paint,
        Paint::Text {
            run: 1,
            color: Some(0xff0000ff),
            ..
        }
    )));
}

#[test]
fn fallback_starts_a_group_and_stops_at_the_next_sequence_or_independent_box() {
    let page = "<style>body{margin:0;line-height:20px}span{display:run-in}</style>\
        left<span>A</span> tail<span>B</span><div style='display:flow-root;padding:3px'>C</div>\
        <span>D</span><img style='display:block' width=10 height=7><span>E</span>";
    assert_eq!(
        positions(&render(page, 320.)),
        [
            ("left", 0., 0.),
            ("A tail", 0., 20.),
            ("B", 0., 40.),
            ("C", 3., 63.),
            ("D", 0., 86.),
            ("E", 0., 113.)
        ]
    );
}

#[test]
fn whitespace_joins_siblings_without_inventing_a_separator() {
    let page = "<style>body{margin:0;line-height:20px}span{display:run-in}</style>\
        <span>A</span> \n <span>B</span>\n<div style='padding-left:5px'>C</div>\
        <span>D</span><div style='padding-left:5px'>E</div>\
        <span>F</span><i style='display:contents;white-space:pre'>  </i><div>G</div>\
        <span>H</span>&nbsp;<div>I</div>";
    let scene = render(page, 320.);
    assert!(scene.runs[3].font.italic);
    assert_eq!(
        positions(&scene),
        [
            ("A B C", 5., 0.),
            ("DE", 5., 20.),
            ("F", 0., 40.),
            ("  ", 10., 40.),
            ("G", 0., 60.),
            ("H\u{a0}", 0., 80.),
            ("I", 0., 100.)
        ]
    );
}

#[test]
fn nested_run_ins_stay_inline_and_block_children_prevent_merging() {
    let page = "<style>body{margin:0;line-height:20px}span{display:run-in}</style>\
        <span>A<span>B</span>C</span><div style='padding-left:4px'>D</div>\
        <span>E<div>F</div>G</span><div style='padding-left:5px'>H</div>";
    assert_eq!(
        positions(&render(page, 320.)),
        [
            ("ABCD", 4., 0.),
            ("E", 0., 20.),
            ("F", 0., 40.),
            ("G", 0., 60.),
            ("H", 5., 80.)
        ]
    );
}

#[test]
fn source_order_controls_markers_links_and_duplicate_ids() {
    let page = "<style>body,ol{margin:0;padding:0;line-height:20px}\
        li{display:run-in list-item}a{display:list-item;margin-left:60px;padding-top:3px}</style>\
        <ol start=7><li style='list-style-type:none'></li><li hidden></li>\
        <li id=x value=10 style='padding-top:1px'>A</li><a href=next id=x>B</a>\
        <li>C</li><div>D</div></ol>";
    let scene = render(page, 320.);
    assert_eq!(scene.anchors["x"], 2.);
    assert_eq!(scene.runs[0].text, "11.");
    assert_eq!(scene.runs[0].link, Some(0));
    assert_eq!(scene.hit_test(22., 3.), Some(0));
    assert_eq!(scene.hit_test(60., 3.), None);
    assert_eq!(scene.hit_test(110., 3.), Some(0));
    assert_eq!(
        scene
            .runs
            .iter()
            .map(|r| r.text.as_str())
            .collect::<String>(),
        "11.10. AB12. CD"
    );
}

#[test]
fn spellings_match_an_authored_prefix_at_two_widths() {
    for width in [320, 1024] {
        let draw = |source: &str| {
            let scene = render(source, width as f64);
            let view = View {
                width,
                height: 80,
                scroll: 0.,
                scale: 1.,
                focus: None,
            };
            let images = Images::default();
            let mut painter = Painter::new().unwrap();
            let rgba = painter.render(&scene, &images, view).unwrap();
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view, || true)
                    .unwrap_err(),
                PaintError::Cancelled
            );
            (scene, rgba)
        };
        let header = "<style>body{margin:0;line-height:20px}div{width:25%;padding:4px}a{color:red;background:blue;padding-left:3px;list-style-type:decimal;text-decoration:none}</style>";
        for (label, values) in [
            ("", &["run-in", "run-in flow", "flow run-in"][..]),
            (
                "1. ",
                &[
                    "run-in list-item",
                    "list-item run-in",
                    "flow run-in list-item",
                    "run-in flow list-item",
                    "flow list-item run-in",
                    "run-in list-item flow",
                    "list-item run-in flow",
                    "list-item flow run-in",
                ][..],
            ),
        ] {
            let expected = draw(&format!(
                "{header}<div><a href=next id=x>{label}abc</a> defg</div>"
            ));
            assert_eq!(expected.0.height, if width == 320 { 48. } else { 28. });
            for value in values {
                let result = draw(&format!(
                    "{header}<a href=next id=x style='display:none;display:{value}'>abc</a><div> defg</div>"
                ));
                assert_eq!(result.0, expected.0, "{value}");
                assert!(result.1 == expected.1, "{value}");
            }
        }
    }
}

#[test]
fn anonymous_group_stays_inside_its_box_parent() {
    let page = "<body style='margin:0;line-height:20px'>one<a href=next>two\
        <span style='display:contents'><span style='display:run-in'>three</span></span>four</a>five";
    let scene = render(page, 320.);
    assert_eq!(
        positions(&scene),
        [
            ("one", 0., 0.),
            ("two", 30., 0.),
            ("threefour", 0., 20.),
            ("five", 0., 40.)
        ]
    );
    assert_eq!(scene.hit_test(89., 20.), Some(0));
    assert_eq!(scene.hit_test(0., 40.), None);
}

#[test]
fn deep_reparenting_moves_each_image_once_per_layout() {
    let html = format!(
        "<body style='margin:0;line-height:20px'><a href=next style='display:run-in'>\
        <img id=image width=25 height=20 alt=alt></a>{}<div style='padding-left:30px'></div>",
        "<div>".repeat(200)
    );
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for loaded in [false, true] {
        let calls = std::cell::Cell::new(0);
        let scene = with_images(&doc, &styles, 320., &|s, _| s.len() as f64 * 5., &|_| {
            calls.set(calls.get() + 1);
            loaded.then_some(Picture {
                index: 0,
                width: 25,
                height: 20,
            })
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(scene.anchors["image"], 0.);
        assert_eq!(scene.hit_test(29., 0.), None);
        assert_eq!(scene.hit_test(54., 19.), Some(0));
        assert_eq!(scene.hit_test(55., 19.), None);
        assert_eq!(scene.height, 20.);
    }
}

#[test]
fn image_breaks_use_the_destination_as_common_ancestor() {
    for (source, target, y) in [("nowrap", "normal", 20.), ("normal", "nowrap", 0.)] {
        let page = format!(
            "<body style='margin:0;line-height:20px;white-space:{source}'>\
             <img style='display:run-in' width=15 height=20>\
             <div style='white-space:{target};width:15px'>B</div>"
        );
        assert_eq!(render(&page, 320.).runs[0].y, y);
    }
}

mod boundaries;
