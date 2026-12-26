use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

#[test]
fn nested_wrappers_flow_through_mixed_children_without_wrapper_geometry() {
    let source = "<style>body{margin:0;line-height:20px}
        .flat{display:contents;width:1px;height:90px;margin:8px;
              padding:7px;border:3px solid black;background:red}
        .flat > section{width:50%;background:blue}
        body > section{display:none}</style>\
        A<a href=gone class=flat><span hidden>skip</span></a>\
        <a href=next class=flat id=wrapper style='color:green'>B\
        <span class=flat id=inner><section id=target>C</section></span>\
        <span style='display:none' id=gone>skip</span>D</a>E";
    let control = "<body style='margin:0;line-height:20px'>A\
        <a href=next style='color:green'>B\
        <section id=target style='width:50%;background:blue'>C</section>D</a>E";
    for width in [320, 1024] {
        let scene = render(source, width as f64);
        assert_eq!(scene, render(control, width as f64));
        assert_eq!(scene.links, ["next"]);
        assert_eq!(scene.anchors.len(), 1);
        assert_eq!(scene.anchors["target"], 20.);
        assert_eq!(scene.height, 60.);
        let runs: Vec<_> = scene
            .runs
            .iter()
            .map(|r| (r.text.as_str(), r.x, r.y))
            .collect();
        assert_eq!(
            runs,
            [
                ("A", 0., 0.),
                ("B", 10., 0.),
                ("C", 0., 20.),
                ("D", 0., 40.),
                ("E", 10., 40.),
            ]
        );
        assert_eq!(scene.hit_test(9., 0.), None);
        for (y, end) in [(0., 20.), (20., width as f64 / 2.), (40., 10.)] {
            assert_eq!(scene.hit_test(end - 1., y), Some(0));
            assert_eq!(scene.hit_test(end, y), None);
        }

        // Repeat with real advances. Compare the entire pinned-font scene
        // before replay so identical pixels cannot hide an extra hit region.
        let draw = |html: &str| {
            let doc = parse([html.as_bytes()], None).unwrap();
            let styles = crate::css::compute(&doc, &|_| None);
            let mut painter = Painter::new().unwrap();
            let scene = layout(&doc, &styles, width as f64, &|s, f| painter.measure(s, f));
            let view = View {
                width,
                height: 80,
                scale: 1.,
                scroll: 0.,
                focus: None,
            };
            let images = Images::default();
            let rgba = painter.render(&scene, &images, view).unwrap();
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view, || true)
                    .unwrap_err(),
                PaintError::Cancelled
            );
            (scene, rgba)
        };
        let actual = draw(source);
        let expected = draw(control);
        assert_eq!(actual.0, expected.0);
        assert!(actual.1 == expected.1);
        let last = (20 * width + width / 2 - 1) * 4;
        assert_eq!(
            &actual.1[last..last + 8],
            [0, 0, 255, 255, 255, 255, 255, 255]
        );
    }
}

#[test]
fn boxless_ancestors_preserve_wrapped_targets_and_whitespace() {
    let scene = render(
        "<body style='margin:0;line-height:20px'>A \
        <div id=x style='display:contents;white-space:pre-line;color:red'>\
        <a id=wrapped href=go style='color:inherit'>BC</a>  \n D</div>E",
        30.,
    );
    assert_eq!(scene.anchors["wrapped"], 20.);
    assert!(!scene.anchors.contains_key("x"));
    assert_eq!(scene.height, 60.);
    assert_eq!(scene.hit_test(19., 20.), Some(0));
    assert_eq!(scene.hit_test(20., 20.), None);
    assert_eq!(scene.runs[2].text, "D");
    assert_eq!(scene.runs[3].x, 10.);
    assert!(matches!(
        scene.items[1].paint,
        Paint::Text {
            color: Some(0xff0000ff),
            ..
        }
    ));
}

#[test]
fn images_and_breaks_obey_their_own_computed_display() {
    let html = "<body style='margin:0;line-height:20px'>\
        <a href=go style='display:contents;white-space:nowrap;padding:40px'>A\
        <br style='display:contents'><img style='display:inherit' alt=gone>\
        <img id=pic width=15 height=20 alt=X></a><img width=15 height=20 alt=Y>";
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for loaded in [false, true] {
        let count = std::cell::Cell::new(0);
        let scene = with_images(&doc, &styles, 15., &|s, _| s.len() as f64 * 10., &|_| {
            count.set(count.get() + 1);
            loaded.then_some(Picture {
                index: 0,
                width: 15,
                height: 20,
            })
        });
        assert_eq!(count.get(), 2);
        // The first image stays with A. The second uses the body's wrap mode.
        assert_eq!(scene.anchors["pic"], 0.);
        assert_eq!(scene.height, 40. + BELOW);
        assert_eq!(scene.hit_test(24., 0.), Some(0));
        assert_eq!(scene.hit_test(25., 0.), None);
        assert_eq!(scene.hit_test(0., 20. + BELOW), None);
        if loaded {
            assert_eq!(scene.items[1].paint, Paint::Image { index: 0 });
            assert_eq!(
                scene.items[1].bounds,
                Rect {
                    x: 10.,
                    y: 0.,
                    width: 15.,
                    height: 20.
                }
            );
        } else {
            assert_eq!(scene.runs[1].text, "X");
            assert_eq!(scene.runs[2].text, "Y");
        }
    }
}

#[test]
fn empty_wrappers_preserve_collapsing_margins_and_inline_fragments() {
    let source = "<body style='margin:0;line-height:20px'>\
        <span style='padding:0 4px;background:blue'>A\
        <div style='display:contents;margin:20px'>\
        <div style='height:10px;margin-bottom:8px'></div>\
        <span style='display:contents;line-height:100px;padding:10px' id=empty></span>\
        <div style='height:10px;margin-top:5px'></div></div>B</span>";
    let scene = render(source, 320.);
    assert_eq!(scene.height, 68.);
    assert_eq!(scene.runs[1].y, 48.);
    assert!(scene.anchors.is_empty());
    assert_eq!(
        scene,
        render(
            "<body style='margin:0;line-height:20px'>\
        <span style='padding:0 4px;background:blue'>A\
        <div style='height:10px;margin-bottom:8px'></div>\
        <div style='height:10px;margin-top:5px'></div>B</span>",
            320.
        )
    );
}

#[test]
fn unsized_alt_text_restores_its_parent_wrap_mode_before_the_next_image() {
    for display in ["inline", "contents"] {
        let scene = render(
            &format!(
                "<body style='margin:0;line-height:20px'><div style='display:{display}'>\
            <img style='white-space:nowrap' alt=A><img id=pic width=15 height=20></div>"
            ),
            15.,
        );
        assert_eq!(scene.anchors["pic"], 20., "{display}");
        assert_eq!(scene.height, 40.);
    }
}
