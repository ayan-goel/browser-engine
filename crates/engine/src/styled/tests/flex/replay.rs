use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

#[test]
fn all_spellings_paint_the_authored_row_and_recover_from_cancellation() {
    let mut painter = Painter::new().unwrap();
    for width in [320, 1024] {
        let view = View {
            width,
            height: 100,
            scale: 1.,
            scroll: 0.,
            focus: None,
        };
        let mut draw = |role: &str| {
            let row = format!(
                "<span id=row style='display:none;display:{role};width:50%;background:blue'>\
                <a href=a style='width:30px'>A</a><div>B</div></span>"
            );
            let page = if role.contains("run-in") {
                format!("{row}<div style='padding-left:20px'>C</div>")
            } else {
                format!("<div style='padding-left:20px'>{row}C</div>")
            };
            let scene = render(
                &format!("<body style='margin:0;line-height:20px'>{page}"),
                width as f64,
            );
            assert_eq!(scene.hit_test(49., 19.), Some(0));
            assert_eq!(scene.hit_test(50., 19.), None);
            assert_eq!(scene.anchors["row"], 0.);
            let images = Images::default();
            assert_eq!(
                painter.render_with_cancel(&scene, &images, view, || true),
                Err(PaintError::Cancelled)
            );
            let pixels = painter.render(&scene, &images, view).unwrap();
            assert_eq!(&pixels[4 * 100..4 * 101], &[0, 0, 255, 255]);
            (scene, pixels)
        };
        let block = draw("flex");
        assert_eq!(
            positions(&block.0),
            [("A", 20., 0.), ("B", 50., 0.), ("C", 20., 20.)]
        );
        for role in ["block flex", "flex block"] {
            assert!(draw(role) == block, "{role}");
        }
        let inline = draw("inline-flex");
        assert_eq!(
            positions(&inline.0),
            [
                ("A", 20., 0.),
                ("B", 50., 0.),
                ("C", 10. + width as f64 / 2., 0.)
            ]
        );
        for role in ["inline flex", "flex inline", "run-in flex", "flex run-in"] {
            assert!(draw(role) == inline, "{role}");
        }
    }
}

#[test]
fn inline_container_wraps_whole_and_uses_first_line_of_first_item() {
    let page = "<body style='margin:0;line-height:20px'>AA<span style='display:inline-flex'>\
        <span>A<br>B</span><span>CC</span></span>D";
    assert_eq!(
        positions(&render(page, 60.)),
        [
            ("AA", 0., 0.),
            ("A", 20., 0.),
            ("B", 20., 20.),
            ("CC", 30., 0.),
            ("D", 50., 0.)
        ]
    );
    assert_eq!(
        positions(&render(page, 49.)),
        [
            ("AA", 0., 0.),
            ("A", 0., 20.),
            ("B", 0., 40.),
            ("CC", 10., 20.),
            ("D", 30., 20.)
        ]
    );
}

#[test]
fn table_probes_and_flex_share_one_image_lookup_per_layout() {
    let page = "<body style='margin:0;line-height:20px'><div style='display:table'>\
        <div style='display:table-cell'><div style='display:flex'>\
        <a href=pic style='display:contents'><img id=i alt=alt></a>\
        <img hidden><span>Y</span></div></div><div style='display:table-cell'>Z</div></div>";
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for loaded in [false, true] {
        let calls = std::cell::Cell::new(0);
        let scene = with_images(&doc, &styles, 320., &|s, _| s.len() as f64 * 10., &|_| {
            calls.set(calls.get() + 1);
            loaded.then_some(Picture {
                index: 7,
                width: 40,
                height: 24,
            })
        });
        assert_eq!(calls.get(), 1);
        let w = if loaded { 40. } else { 30. };
        assert_eq!(scene.runs.last().unwrap().x, w + 10.);
        assert_eq!(scene.anchors["i"], 0.);
        assert_eq!(scene.hit_test(w - 1., 1.), Some(0));
        assert_eq!(scene.hit_test(w, 1.), None);
        if loaded {
            let image = scene
                .items
                .iter()
                .find(|i| matches!(i.paint, Paint::Image { index: 7 }))
                .unwrap();
            assert_eq!(image.bounds.height, 24.);
        } else {
            assert_eq!(scene.runs[0].text, "alt");
        }
    }
}
