//! Check cascade, clipped geometry, and pixels against hand-derived rectangles.
use engine::{
    css::{self, Overflow::*},
    html::{self, Document, NodeId, NodeKind},
    image::Images,
    layout::{Rect, Scene},
    paint::{PaintError, Painter, View},
    styled::{self, ScrollOffset},
};

fn render(body: &str) -> Scene {
    let html = format!("<body style='margin:0'>{body}");
    let doc = html::parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 32., &|_, _| panic!("unexpected text"))
}

#[test]
fn padding_clips_descendants_but_leaves_the_border_and_sibling_in_place() {
    let scene = render(
        "<div style='overflow:hidden;width:4px;height:2px;padding:1px;border:1px solid black;background:blue'>\
         <a href=next style='display:block;width:10px;height:8px;background:red'></a></div>\
         <div id=after style='height:1px'></div>",
    );
    assert_eq!(scene.height, 7.);
    assert_eq!(scene.anchors["after"], 6.);
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = View {
        width: 10,
        height: 10,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let mut checks = 0;
    let stopped = painter.render_with_cancel(&scene, &images, view, || {
        checks += 1;
        checks == 4
    });
    assert_eq!(stopped, Err(PaintError::Cancelled));
    let frame = painter.render(&scene, &images, view).unwrap();
    for (i, pixel) in frame.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = (i % 10, i / 10);
        let link = (2..7).contains(&x) && (2..5).contains(&y);
        let color = if link {
            [255, 0, 0, 255]
        } else if (1..7).contains(&x) && (1..5).contains(&y) {
            [0, 0, 255, 255]
        } else if x < 8 && y < 6 {
            [0, 0, 0, 255]
        } else {
            [255; 4]
        };
        assert_eq!(*pixel, color, "x={x} y={y}");
        assert_eq!(scene.hit_test(x as f64, y as f64), link.then_some(0));
    }
}

fn node(
    doc: &Document,
    styles: &std::collections::HashMap<NodeId, css::Computed>,
    key: &str,
) -> NodeId {
    *styles
        .keys()
        .find(|&&id| {
            matches!(&doc.get(id).unwrap().kind, NodeKind::Element { attributes, .. }
            if attributes.get("id").is_some_and(|s| s == key))
        })
        .unwrap()
}

#[test]
fn authored_overflow_matrix() {
    let cases = [
        ("", Visible),
        ("overflow:visible", Visible),
        ("overflow:hidden", Hidden),
        ("overflow:clip", Clip),
        ("overflow:auto", Auto),
        ("overflow:scroll", Scroll),
        ("OVERFLOW:HiDDen", Hidden),
        (r"overflow:cl\69 p", Clip),
        ("overflow:inherit", Auto),
        ("overflow:clip;overflow:initial", Visible),
        ("overflow:clip;overflow:unset", Visible),
        ("overflow:clip;overflow:revert", Visible),
        ("overflow:clip;overflow:revert-layer", Visible),
        ("overflow:hidden!important;overflow:visible", Hidden),
        ("overflow:visible!important;overflow:auto", Visible),
        ("overflow:hidden;overflow:scroll", Scroll),
        ("overflow:auto;overflow:clip!important", Clip),
        ("overflow:scroll;overflow:", Scroll),
        ("overflow:clip;overflow:none", Clip),
        ("overflow:hidden;overflow:visible clip", Hidden),
        ("overflow:hidden;overflow:auto,", Hidden),
        ("overflow:auto;overflow:\"hidden\"", Auto),
        ("overflow:clip;overflow:1px", Clip),
        ("overflow:scroll;overflow:hi/**/dden", Scroll),
    ];
    let mut seen = std::collections::HashSet::new();
    let mut failed = Vec::new();
    for (rule, mode) in cases {
        assert!(seen.insert(rule));
        let page = format!(
            "<body style='margin:0'><section style='display:contents;overflow:auto'>\
             <div id=p style='width:4px;height:3px;{rule}'>\
             <a id=c href=link style='display:block;background:red;width:9px;height:10px'></a></div></section>"
        );
        let doc = html::parse([page.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| None);
        let id = node(&doc, &styles, "p");
        let child = node(&doc, &styles, "c");
        let offsets = [(id, ScrollOffset { x: 15., y: 2. })].into();
        let scene =
            styled::with_scroll_offsets(&doc, &styles, 16., &|_, _| 0., &|_| None, &offsets);
        // A 9 × 10 child in 4 × 3 has five spare columns and seven rows.
        let (x, y, w, h) = match mode {
            Visible => (0., 0., 9., 10.),
            Clip => (0., 0., 4., 3.),
            _ => (-5., -2., 4., 3.),
        };
        let expected = Rect {
            x: 0.,
            y: 0.,
            width: w,
            height: h,
        };
        if styles[&id].overflow() != mode
            || styles[&child].overflow() != Visible
            || scene.height != h
            || scene.link_bounds(0) != Some(expected)
            || !scene
                .items
                .iter()
                .any(|i| i.link == Some(0) && (i.bounds.x, i.bounds.y) == (x, y))
            || scene.hit_test(w - 0.5, h - 0.5) != Some(0)
            || scene.hit_test(w, h - 0.5).is_some()
            || scene.hit_test(w - 0.5, h).is_some()
        {
            failed.push((rule, scene));
        }
    }
    assert_eq!(seen.len(), 24);
    println!(
        "Local overflow selected=24 passed={} failed={} skipped=0",
        24 - failed.len(),
        failed.len()
    );
    assert!(failed.is_empty(), "{failed:?}");
}

#[path = "overflow_scroll/offsets.rs"]
mod offsets;

#[test]
fn auto_height_uses_the_flow_end_even_if_a_grandchild_overflows_it() {
    let scene = offsets::scroll(
        "<div id=p style='overflow:auto'><div style='height:3px'>\
         <a id=ink href=x style='display:block;height:8px;background:red'></a></div></div>",
        &[("p", 0., 100.)],
    );
    assert_eq!(scene.anchors["ink"], -5.);
    assert_eq!(scene.height, 3.);
    assert_eq!(scene.hit_test(0., 3.), None);
}

#[test]
fn transparent_clipping_surface_intercepts_an_earlier_link() {
    let scene = render(
        "<a href=earlier style='display:block;height:6px;background:red'></a>\
        <div style='margin-top:-6px;width:4px;height:6px;overflow:hidden'></div>",
    );
    assert_eq!(scene.hit_test(4., 1.), Some(0));
    assert_eq!(scene.hit_test(3., 1.), None);
}
