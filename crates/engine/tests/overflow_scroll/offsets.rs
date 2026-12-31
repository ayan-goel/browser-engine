use super::*;

pub(super) fn scroll(body: &str, offsets: &[(&str, f64, f64)]) -> Scene {
    let page = format!("<body style='margin:0'>{body}");
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let requests = offsets
        .iter()
        .map(|&(key, x, y)| (node(&doc, &styles, key), ScrollOffset { x, y }))
        .collect();
    styled::with_scroll_offsets(
        &doc,
        &styles,
        20.,
        &|text, _| text.len() as f64 * 4.,
        &|_| None,
        &requests,
    )
}

#[test]
fn nested_scroll_intersects_moving_clips_and_keeps_outer_geometry() {
    let page = "<div style='height:4px'></div>\
        <div id=p style='overflow:auto;width:6px;height:5px'>\
        <div id=q style='margin-left:3px;margin-top:2px;overflow:scroll;width:6px;height:6px'>\
        <a id=r href=ink style='display:block;width:10px;height:9px;background:red'></a>\
        </div></div><div id=last style='height:2px'></div>";
    let scene = scroll(page, &[("p", 1., 1.), ("q", 99., 99.)]);
    // Inner port [3,9) × [6,12) shifts by (-1,-1) before clipping.
    // Its child shifts by another (-4,-3), with no extra outer range.
    assert_eq!(scene.anchors["p"], 4.);
    assert_eq!(scene.anchors["q"], 5.);
    assert_eq!(scene.anchors["r"], 2.);
    assert_eq!(scene.anchors["last"], 9.);
    assert_eq!(scene.height, 11.);
    let item = scene.items.iter().find(|i| i.link == Some(0)).unwrap();
    assert_eq!((item.bounds.x, item.bounds.y), (-2., 2.));
    assert_eq!(
        item.clip,
        Some(Rect {
            x: 2.,
            y: 5.,
            width: 4.,
            height: 4.
        })
    );
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = View {
        width: 20,
        height: 12,
        scale: 2.,
        scroll: 3.,
        focus: None,
    };
    let frame = painter.render(&scene, &images, view).unwrap();
    assert_eq!(
        frame,
        painter
            .render_window(&scene, &images, View { scroll: 0., ..view }, 6)
            .unwrap()
    );
    for (i, pixel) in frame.chunks_exact(4).enumerate() {
        let (x, y) = (i % 20, i / 20);
        let red = (4..12).contains(&x) && (4..12).contains(&y);
        assert_eq!(pixel, if red { [255, 0, 0, 255] } else { [255; 4] });
        assert_eq!(
            scene.hit_test_scrolled(x as f64 / 2., y as f64 / 2., 3.),
            red.then_some(0)
        );
    }
    let end = scroll(page, &[("p", 99., 99.)]);
    assert_eq!(end.anchors["q"], 3.);
    assert_eq!(
        end.link_bounds(0),
        Some(Rect {
            x: 0.,
            y: 4.,
            width: 6.,
            height: 5.
        })
    );
}

#[test]
fn rejected_axes_and_relayout_cannot_keep_old_offsets() {
    let page = "<div id=p style='overflow:auto;width:6px;height:4px;padding:1px;line-height:8px'>\
        <a href=t>abcd</a></div>";
    let original = scroll(page, &[]);
    for (x, y) in [
        (f64::NAN, -1.),
        (f64::INFINITY, f64::NEG_INFINITY),
        (0., 0.),
    ] {
        assert_eq!(scroll(page, &[("p", x, y)]), original);
    }
    let shifted = scroll(page, &[("p", 1.5, 99.)]);
    let run = &shifted.runs[0];
    assert_eq!((run.x, run.y), (-0.5, -3.));
    let item = shifted
        .items
        .iter()
        .find(|i| matches!(i.paint, engine::layout::Paint::Text { .. }))
        .unwrap();
    assert_eq!(run.bounds(), item.bounds);
    assert_eq!(
        shifted.link_bounds(0),
        Some(Rect {
            x: 0.,
            y: 0.,
            width: 8.,
            height: 5.
        })
    );
    assert_eq!(scroll(page, &[]), original);
}

#[test]
fn empty_space_counts_and_fully_hidden_links_drop_out_of_focus() {
    let body = "<div id=p style='overflow:hidden;width:6px;height:4px'>\
        <a href=first style='display:block;background:green;height:4px'></a>\
        <a href=last style='display:block;background:green;height:4px'></a>\
        <div style='width:11px;height:1px'></div></div>";
    let first = scroll(body, &[]);
    let last = scroll(body, &[("p", 20., 20.)]);
    assert_eq!(first.links, ["first"]);
    assert_eq!(last.links, ["last"]);
    assert_eq!(
        last.link_bounds(0),
        Some(Rect {
            x: 0.,
            y: 0.,
            width: 1.,
            height: 3.
        })
    );
}

#[test]
fn the_owner_stays_hittable_when_the_child_moves() {
    let page = "<a href=owner id=p style='display:block;overflow:auto;width:8px;height:4px'>\
        <div style='width:2px;height:6px;background:red'></div></a>";
    let scene = scroll(page, &[("p", 4., 5.)]);
    assert_eq!(
        scene.link_bounds(0),
        Some(Rect {
            x: 0.,
            y: 0.,
            width: 8.,
            height: 4.
        })
    );
    assert_eq!(scene.hit_test(7., 3.), Some(0));
    assert_eq!(scene.hit_test(1., 4.), None);
}

#[test]
fn a_zero_clip_never_erases_prior_sibling_overflow() {
    let body = "<div style='height:1px'><div style='height:12px'></div></div>\
        <div id=p style='overflow:clip;height:0'>\
        <a href=hidden style='display:block;background:green;height:50px'></a></div>";
    let scene = scroll(body, &[("p", 10., 10.)]);
    assert_eq!(scene.height, 12.);
    assert!(scene.links.is_empty());
}

#[test]
fn foreign_requests_have_no_effect_and_a_gradient_keeps_its_origin() {
    let page = "<body style='margin:0'><div id=p style='width:2px;height:1px;overflow:scroll;\
        background:linear-gradient(to right,black,white)'>\
        <div style='width:4px;height:1px;background:linear-gradient(to right,black,white)'></div></div>";
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let other = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let stale = node(&other, &css::compute(&other, &|_| None), "p");
    let mut offsets = [(stale, ScrollOffset { x: 4., y: 1. })]
        .into_iter()
        .collect();
    let layout = |map: &engine::map::HashMap<_, _>| {
        styled::with_scroll_offsets(&doc, &styles, 20., &|_, _| 0., &|_| None, map)
    };
    assert_eq!(
        layout(&offsets),
        styled::layout(&doc, &styles, 20., &|_, _| 0.)
    );
    offsets.insert(node(&doc, &styles, "p"), ScrollOffset { x: 4., y: 1. });
    let scene = layout(&offsets);
    assert_eq!(scene.items[0].bounds.x, 0.);
    assert_eq!(scene.items[0].clip, None);
    let view = View {
        width: 3,
        height: 1,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    // The last two columns sample 5/8 and 7/8 of the original ramp.
    let pixels = Painter::new()
        .unwrap()
        .render(&scene, &Images::default(), view)
        .unwrap();
    assert_eq!(
        pixels,
        [159, 159, 159, 255, 223, 223, 223, 255, 255, 255, 255, 255]
    );
}
