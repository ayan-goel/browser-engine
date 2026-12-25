//! Independent geometry and frame expectations for overlapping effects.
use engine::{
    css,
    html::{self, NodeKind},
    image::Images,
    paint::{Painter, View},
    styled::{self, ScrollOffset},
};

fn scene(body: &str, shift: f64) -> engine::layout::Scene {
    let input = format!("<body style='margin:0'>{body}");
    let doc = html::parse([input.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let offsets = styles
        .keys()
        .filter_map(|&id| {
            let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
                return None;
            };
            (attributes.get("id")?.as_str() == "port")
                .then_some((id, ScrollOffset { x: shift, y: shift }))
        })
        .collect();
    styled::with_scroll_offsets(
        &doc,
        &styles,
        20.,
        &|s, _| s.len() as f64 * 8.,
        &|_| None,
        &offsets,
    )
}

fn check(
    scene: &engine::layout::Scene,
    scroll: f64,
    expected: impl Fn(f64, f64) -> (u32, Option<&'static str>),
) {
    let mut painter = Painter::new().unwrap();
    for scale in [1., 2.] {
        let view = View {
            width: (20. * scale) as usize,
            height: (16. * scale) as usize,
            scale,
            scroll,
            focus: None,
        };
        let data = painter.render(scene, &Images::default(), view).unwrap();
        for (i, pixel) in data.as_chunks::<4>().0.iter().enumerate() {
            let x = ((i % view.width) as f64 + 0.5) / scale;
            let y = ((i / view.width) as f64 + 0.5) / scale;
            let (color, link) = expected(x, y);
            assert_eq!(*pixel, color.to_be_bytes(), "scroll {scroll} at {x},{y}");
            let target = scene
                .hit_test_scrolled(x, y, scroll)
                .map(|id| scene.links[id].as_str());
            assert_eq!(target, link, "scroll {scroll} at {x},{y}");
        }
    }
}

#[test]
fn clipped_child_moves_inside_the_translated_port() {
    let page = "<div id=port style='width:8px;height:6px;overflow:auto;transform:translate(4px,2px)'>\
              <div style='height:6px'></div><a href=read style='display:block;width:14px;height:6px;\
              background:blue;border-radius:50%'></a></div>";
    // Both offsets clamp to six. The ellipse center moves with the
    // content, while the clip moves with the transformed scrollport.
    let moved = scene(page, 99.);
    assert_eq!(moved, scene(page, 6.));
    check(&moved, 0., |x, y| {
        let ellipse = ((x - 5.) / 7.).powi(2) + ((y - 5.) / 3.).powi(2);
        if (4.0..12.).contains(&x) && (2.0..8.).contains(&y) && ellipse <= 1. {
            (0x0000ffff, Some("read"))
        } else {
            (0xffffffff, None)
        }
    });
}

#[test]
fn rounded_sticky_layer_reveals_the_link_below_it() {
    let page = "<div style='height:4px'></div><section>\
        <a href=head style='display:block;position:sticky;top:0;width:8px;height:8px;\
        background:linear-gradient(red,red);border-radius:50%'></a>\
        <a href=body style='display:block;background:blue;height:24px'></a>\
        </section><div style='height:60px'></div>";
    let header = scene(page, 0.);
    for scroll in [12., 19.25, 30.] {
        let top = (28.0_f64 - scroll).min(0.);
        check(&header, scroll, |x, y| {
            if (x - 4.).powi(2) + (y - top - 4.).powi(2) <= 16. {
                (0xff0000ff, Some("head"))
            } else if (12.0..36.).contains(&(y + scroll)) {
                (0x0000ffff, Some("body"))
            } else {
                (0xffffffff, None)
            }
        });
    }
}

#[test]
fn transform_and_scroll_update_text_run_coordinates_together() {
    let result = scene(
        "<div id=port style='overflow:scroll;width:12px;height:10px'>\
        <div style='height:10px'></div><div style='transform:scaleX(2);line-height:10px;width:20px'>\
        <a href=read>ABC</a></div></div>",
        5.,
    );
    let run = &result.runs[0];
    let item = result
        .items
        .iter()
        .find(|item| matches!(item.paint, engine::layout::Paint::StretchedText { .. }))
        .unwrap();
    assert_eq!(run.bounds(), item.bounds);
    assert_eq!(run.y, 5.);
    assert_eq!(item.visible().height, 5.);
    assert_eq!(result.hit_test(2., 6.), Some(0));
    assert_eq!(result.hit_test(2., 10.), None);
}

#[test]
fn sticky_descendants_stay_with_their_own_clips_and_transforms() {
    for parent in ["overflow:hidden", "transform:translateY(2px)"] {
        let page = scene(
            &format!(
                "<div style='height:24px;{parent}'>\
            <a href=top style='display:block;height:4px;position:sticky;top:0;background:red'></a>\
            <a href=under style='display:block;height:28px;background:blue'></a></div>"
            ),
            0.,
        );
        // The first link scrolls away with its ancestor. Hoisting it into
        // the viewport would bypass the clip or leave the transform behind.
        check(&page, 8., |_, _| (0x0000ffff, Some("under")));
        if parent == "overflow:hidden" {
            check(&page, 24., |_, _| (0xffffffff, None));
        }
    }
}

#[test]
fn a_transparent_translated_box_blocks_hits_only_inside_its_curve() {
    let page = scene(
        "<a href=base style='display:block;height:16px;background:red'></a>\
        <div style='width:8px;height:8px;transform:translate(4px,-12px);border-radius:50%'></div>",
        0.,
    );
    check(&page, 0., |x, y| {
        let outside = (x - 8.).powi(2) + (y - 8.).powi(2) > 16.;
        (0xff0000ff, outside.then_some("base"))
    });
}
