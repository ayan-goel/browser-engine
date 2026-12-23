use super::*;
use crate::html::ParseError;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

fn view(width: usize) -> View {
    View {
        width,
        height: 100,
        scale: 1.,
        scroll: 0.,
        focus: None,
    }
}

#[test]
fn every_spelling_matches_the_same_box_at_the_destination() {
    let groups = [
        (
            "inline-block",
            &[
                "inline-block",
                "inline flow-root",
                "flow-root inline",
                "flow-root run-in",
                "run-in flow-root",
            ][..],
        ),
        (
            "inline flow-root list-item",
            &[
                "flow-root inline list-item",
                "inline flow-root list-item",
                "flow-root list-item inline",
                "inline list-item flow-root",
                "list-item inline flow-root",
                "list-item flow-root inline",
                "flow-root run-in list-item",
                "run-in flow-root list-item",
                "flow-root list-item run-in",
                "run-in list-item flow-root",
                "list-item run-in flow-root",
                "list-item flow-root run-in",
            ][..],
        ),
    ];
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for width in [320, 1024] {
        let mut draw = |role: &str| {
            let css = "<style>body{margin:0;line-height:20px}div{width:50%;padding:5px}a{width:50%;padding:3px;background:blue;color:red;list-style-type:decimal}</style>";
            let item = format!("<a href=go id=x style='display:none;display:{role}'>ABC DEF</a>");
            let html = if role.contains("run-in") {
                format!("{css}{item}<div>Z</div>")
            } else {
                format!("{css}<div>{item}Z</div>")
            };
            let scene = render(&html, width as f64);
            assert_eq!(scene.hit_test(5., 5.), Some(0));
            assert_eq!(scene.hit_test((width / 4 + 11) as f64, 5.), None);
            let frame = painter.render(&scene, &images, view(width)).unwrap();
            assert_eq!(&frame[(width * 5 + 5) * 4..][..4], &[0, 0, 255, 255]);
            assert_eq!(
                painter.render_with_cancel(&scene, &images, view(width), || true),
                Err(PaintError::Cancelled)
            );
            (scene, frame)
        };
        for (reference, spellings) in groups {
            let expected = draw(reference);
            for role in spellings {
                let actual = draw(role);
                assert_eq!(actual.0, expected.0, "{role}");
                assert!(actual.1 == expected.1, "{role}");
            }
        }
    }
}

#[test]
fn independent_contexts_stop_fixup_and_keep_source_id_ownership() {
    let scene = render(
        "<body style='margin:0;line-height:20px'><div id=x style='height:5px'></div>\
        <span style='display:run-in flow-root'><img style='display:block' id=x width=1 height=2>\
        <span style='display:run-in'>A</span><div style='padding-left:6px'>B</div></span>\
        <div style='padding-left:4px'>C</div>",
        320.,
    );
    assert_eq!(scene.anchors["x"], 0.);
    assert_eq!(positions(&scene), [("AB", 10., 7.), ("C", 30., 7.)]);
}

#[test]
fn nested_auto_widths_take_one_measurement_pass_and_one_layout() {
    for count in [253, 254, 255] {
        let html = format!(
            "<style>span{{display:inline-block;padding-left:1px}}</style>{}A",
            "<span>".repeat(count)
        );
        let result = parse([html.as_bytes()], None);
        if count == 255 {
            assert_eq!(result.unwrap_err(), ParseError::Limit("nesting"));
            continue;
        }
        let doc = result.unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let calls = std::cell::Cell::new(0);
        let scene = layout(&doc, &styles, 320., &|_, _| {
            calls.set(calls.get() + 1);
            10.
        });
        assert_eq!(calls.get(), 2);
        assert_eq!(scene.runs[0].x, 8. + count as f64);
    }
}

#[test]
fn oversized_text_cannot_hide_in_an_auto_box() {
    let mut painter = Painter::new().unwrap();
    for count in [4095, 4096, 4097] {
        let html = format!(
            "<span style='display:inline-block'>{}</span>",
            "a".repeat(count)
        );
        let doc = parse([html.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let scene = layout(&doc, &styles, 320., &painter.line_measure());
        let result = painter.render(&scene, &Images::default(), view(320));
        if count == 4097 {
            assert_eq!(result, Err(PaintError::InvalidGeometry));
        } else {
            assert_eq!(result.unwrap().len(), 320 * 100 * 4);
        }
    }
}
