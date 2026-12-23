use super::*;
use crate::html::ParseError;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

#[test]
fn all_grid_spellings_match_two_independent_boxes_after_cancellation() {
    let mut painter = Painter::new().unwrap();
    for width in [320, 1024] {
        let view = View {
            width,
            height: 96,
            scale: 1.,
            scroll: 0.,
            focus: None,
        };
        let css = "<style>body{margin:0;line-height:20px}div{padding-left:8px;width:50%}g{width:50%;padding:2px}a{background:red}span{background:blue}</style>";
        let reference = render(
            &format!(
                "{css}<div><g style='display:block'><a href=x id=i style='display:flow-root'>X</a><span style='display:block'>Y</span></g></div>"
            ),
            width as f64,
        );
        let images = Images::default();
        let frame = painter.render(&reference, &images, view).unwrap();
        for role in [
            "grid",
            "block grid",
            "grid block",
            "inline-grid",
            "grid inline",
            "inline grid",
            "run-in grid",
            "grid run-in",
        ] {
            let item = format!(
                "<g style='display:none;display:{role}'><a href=x id=i>X</a><span>Y</span></g>"
            );
            let page = if role.contains("run-in") {
                format!("{css}{item}<div></div>")
            } else {
                format!("{css}<div>{item}</div>")
            };
            let scene = render(&page, width as f64);
            assert_eq!(scene, reference, "{role}");
            assert_eq!(
                painter.render_with_cancel(&scene, &images, view, || true),
                Err(PaintError::Cancelled)
            );
            assert!(painter.render(&scene, &images, view).unwrap() == frame);
        }
    }
}

#[test]
fn measurement_does_not_repeat_with_nesting_depth() {
    for count in [1, 253, 254, 255] {
        // The implicit html and body consume two of the 256 allowed levels.
        let page = format!(
            "<style>g{{display:inline-grid;padding-left:1px}}</style>{}A",
            "<g>".repeat(count)
        );
        let doc = parse([page.as_bytes()], None);
        if count == 255 {
            assert_eq!(doc.unwrap_err(), ParseError::Limit("nesting"));
            continue;
        }
        let doc = doc.unwrap();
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
fn tables_and_grid_share_image_lookup_and_intrinsic_sizes() {
    let page = format!(
        "<style>body{{margin:0}}g{{display:grid}}t{{display:table}}c{{display:table-cell}}</style>\
        {}<a href=x><img id=i></a>{}",
        "<t><c><g>".repeat(40),
        "</g></c></t>".repeat(40)
    );
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let calls = std::cell::Cell::new(0);
    let scene = with_images(&doc, &styles, 320., &|_, _| 10., &|_| {
        calls.set(calls.get() + 1);
        Some(Picture {
            index: 2,
            width: 48,
            height: 20,
        })
    });
    assert_eq!(calls.get(), 1);
    assert_eq!(scene.anchors["i"], 0.);
    assert_eq!(scene.hit_test(47., 10.), Some(0));
    assert_eq!(scene.hit_test(48., 10.), None);
}
