use engine::{
    css,
    html::{Document, NodeKind, parse},
    image::Images,
    layout::{Paint, Rect, Scene},
    paint::{PaintError, Painter, View},
    styled::{self, Picture},
};
use std::cell::Cell;

fn fixture(scheme: &str) -> Document {
    let html = format!(
        "<style>body{{margin:0;line-height:16px}}#layer{{width:25%}}</style>\
         <div style='height:6px'></div><i style='float:left;width:48px;height:12px'></i>\
         <div style='float:right;width:36px;padding:2px;margin:4px'>A\
         <span id=layer style='position:{scheme}'>\
         <a href=pic><img id=dup src=icon style='float:right;width:50%'></a>\
         <a href=tail style='position:absolute;width:25%;height:90px;background:red'></a>\
         </span></div><a id=dup href=back style='display:block;height:80px;background:blue'></a>"
    );
    parse([html.as_bytes()], None).unwrap()
}

fn draw(doc: &Document, width: f64, picture: Picture) -> Scene {
    let styles = css::compute(doc, &|_| None);
    let calls = Cell::new(0);
    // Pin the single letter's advance so its pen is independent of font metrics.
    let scene = styled::with_images(doc, &styles, width, &|_, _| 8., &|id| {
        assert!(matches!(&doc.get(id).unwrap().kind,
            NodeKind::Element { attributes, .. } if attributes["src"] == "icon"));
        calls.set(calls.get() + 1);
        Some(picture)
    });
    assert_eq!(calls.get(), 1);
    scene
}

fn replay(
    painter: &mut Painter,
    scene: &Scene,
    fresh: &Scene,
    images: &Images,
    view: View,
) -> Vec<u8> {
    let expected = Painter::new().unwrap().render(fresh, images, view).unwrap();
    // Interrupt a started frame and reuse its painter on the same view.
    let mut visits = 0;
    assert_eq!(
        painter.render_with_cancel(scene, images, view, || {
            visits += 1;
            visits == 4
        }),
        Err(PaintError::Cancelled)
    );
    let actual = painter.render(scene, images, view).unwrap();
    assert!(actual == expected);
    actual
}

#[test]
fn floated_parent_translates_inline_origin_and_preserves_viewport_attachment_on_edit() {
    let mut doc = fixture("fixed");
    let layer = *css::compute(&doc, &|_| None)
        .keys()
        .find(|&&id| matches!(&doc.get(id).unwrap().kind,
            NodeKind::Element { attributes, .. } if attributes.get("id").is_some_and(|v| v == "layer")))
        .unwrap();
    let mut images = Images::default();
    // A different slot at zero exposes any accidental image index reset.
    images
        .decode(include_bytes!("../../../tests/fixtures/pattern.gif"))
        .unwrap();
    let index = images
        .decode(include_bytes!("../../../tests/fixtures/pattern.png"))
        .unwrap();
    let image = images.get(index).unwrap();
    let picture = Picture {
        index,
        width: image.width,
        height: image.height,
    };
    let mut painter = Painter::new().unwrap();
    for scheme in ["fixed", "absolute", "fixed"] {
        doc.set_attribute(layer, "style", &format!("position:{scheme}"))
            .unwrap();
        let fixed = scheme == "fixed";
        // At double zoom the two 48 px margin boxes cannot share the row.
        // The right float drops 12 px. Its content starts 6 px inside it.
        for (scale, x, y, size) in [(1., 94., 12., 16.), (2., 30., 24., 8.)] {
            let scene = draw(&doc, 128. / scale, picture);
            let fresh = draw(&fixture(scheme), 128. / scale, picture);
            assert_eq!(scene, fresh);
            assert_eq!(scene.links, ["pic", "tail", "back"]);
            assert_eq!((scene.anchors["layer"], scene.anchors["dup"]), (y, y));
            assert_eq!(scene.height, if fixed { 86. } else { y + 90. });
            let bounds = Rect {
                x: x + size,
                y,
                width: size,
                height: size / 2.,
            };
            assert_eq!(scene.link_bounds(0), Some(bounds));
            assert_eq!(scene.link_scroll_target(0), (!fixed).then_some(bounds));
            assert_eq!(scene.link_scroll_target(1).is_none(), fixed);
            let ink = scene
                .items
                .iter()
                .find(|i| i.paint == Paint::Image { index })
                .unwrap();
            assert_eq!((ink.bounds, ink.link), (bounds, Some(0)));
            for scroll in [0., 10.5] {
                let view = View {
                    width: 128,
                    height: 60 * scale as usize,
                    scale,
                    scroll,
                    focus: None,
                };
                let actual = replay(&mut painter, &scene, &fresh, &images, view);
                let top = if fixed { y } else { y - scroll };
                let pixel = |px: f64, py: f64| {
                    let offset = (py * scale) as usize * view.width + (px * scale) as usize;
                    &actual[4 * offset..4 * offset + 4]
                };
                assert_eq!(pixel(x, top), [255, 0, 0, 255]);
                assert_eq!(pixel(bounds.x, top), [239, 106, 68, 255]);
                if scroll != 0. && !fixed {
                    assert_eq!(pixel(bounds.x, y), [0, 0, 255, 255]);
                }
                let hit = |px, py| scene.hit_test_scrolled(px, py, scroll);
                assert_eq!(hit(x, top), Some(1));
                assert_eq!(hit(x + size / 2., top), None);
                assert_eq!(hit(bounds.x, top), Some(0));
                assert_eq!(hit(bounds.x + size, top), Some(2));
                assert_eq!(hit(bounds.x, top + bounds.height), Some(2));
                assert_eq!(
                    hit(bounds.x, y),
                    Some(if fixed || scroll == 0. { 0 } else { 2 })
                );
            }
        }
    }
}
