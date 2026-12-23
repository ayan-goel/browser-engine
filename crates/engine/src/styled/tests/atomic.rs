use super::*;

fn positions(scene: &Scene) -> Vec<(&str, f64, f64)> {
    scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect()
}

#[test]
fn last_line_aligns_with_neighbors_and_the_full_box_wraps() {
    let html = "<body style='margin:0;line-height:20px'>A\
        <a id=x href=go style='display:inline-block;width:40px;margin:2px auto 3px;\
        padding:4px;border:1px solid red'>BB CC</a>D";
    let scene = render(html, 70.);
    assert_eq!(
        positions(&scene),
        [
            ("A", 0., 27.),
            ("BB", 15., 7.),
            ("CC", 15., 27.),
            ("D", 60., 27.)
        ]
    );
    assert_eq!(scene.anchors["x"], 2.);
    assert_eq!(scene.height, 55.);
    assert_eq!(scene.hit_test(9., 2.), None);
    assert_eq!(scene.hit_test(10., 2.), Some(0));
    assert_eq!(scene.hit_test(59., 51.), Some(0));
    assert_eq!(scene.hit_test(60., 51.), None);
    let scene = render(html, 59.);
    assert_eq!(
        positions(&scene),
        [
            ("A", 0., 0.),
            ("BB", 5., 27.),
            ("CC", 5., 47.),
            ("D", 0., 75.)
        ]
    );
    assert_eq!(scene.anchors["x"], 22.);
}

#[test]
fn shrink_to_fit_uses_block_width_and_unbreakable_minimum() {
    let page = "<body style='margin:0;line-height:20px'>A<a href=x style='display:inline flow-root;padding:2px'>abc de</a>B";
    for (available, width, y) in [(100., 64., 0.), (54., 54., 20.), (32., 34., 20.)] {
        let scene = render(page, available);
        let rect = scene
            .items
            .iter()
            .find(|i| matches!(i.paint, Paint::Fill { .. }))
            .unwrap()
            .bounds;
        assert_eq!((rect.width, rect.y), (width, y));
        assert_eq!(rect.height, if width == 64. { 24. } else { 44. });
    }
    let page = page.replace("margin:0", "margin:0;white-space:nowrap");
    assert_eq!(
        positions(&render(&page, 32.)),
        [("A", 0., 2.), ("abc de", 12., 2.), ("B", 74., 2.)]
    );
}

#[test]
fn nested_block_margins_tabs_targets_and_links_move_once() {
    let page = "<body style='margin:0;line-height:20px'>AA\
        <span style='display:inline-block;width:90%;padding:2px'>\
        <div id=d style='margin:3px 0 6px;padding-left:4px'>\
        <a id=x href=go style='display:inline-block;white-space:pre'>\tA</a></div></span>B";
    let scene = render(page, 100.);
    assert_eq!(scene.anchors["d"], 25.);
    assert_eq!(scene.anchors["x"], 25.);
    assert_eq!(
        positions(&scene),
        [
            ("AA", 0., 0.),
            (" ", 6., 25.),
            ("A", 86., 25.),
            ("B", 0., 53.)
        ]
    );
    assert_eq!(scene.hit_test(95., 44.), Some(0));
    assert_eq!(scene.hit_test(96., 44.), None);
}

#[test]
fn atomic_prefix_and_receiver_keep_distinct_numbering_and_links() {
    let page = "<style>body,ol{margin:0;padding:0;line-height:20px}</style>\
        <ol start=7><a href=x id=first style='display:run-in flow-root list-item;width:50%'>\
        <div>AB</div></a><a href=y style='display:list-item;padding-left:60px;width:120px'>CD</a>";
    let scene = render(page, 320.);
    assert_eq!(scene.links, ["x", "y"]);
    assert_eq!(
        positions(&scene),
        [
            ("8.", -28., 20.),
            ("7. ", 60., 0.),
            ("AB", 60., 20.),
            ("CD", 120., 20.)
        ]
    );
    assert_eq!(scene.hit_test(119., 5.), Some(0));
    assert_eq!(scene.hit_test(120., 25.), Some(1));
    assert_eq!(scene.anchors["first"], 0.);
}

#[test]
fn empty_and_replaced_boxes_align_their_bottom_margin_to_the_baseline() {
    let page = "<body style='margin:0;line-height:20px'>A<a href=x>\
        <span id=empty style='display:inline-block;height:22px;width:10px;margin-bottom:3px'></span>\
        <img id=pic style='display:inline-block;height:23px;width:10px;margin-bottom:2px'></a>";
    let scene = render(page, 320.);
    // The pinned 16 px serif places the strut baseline below its center.
    assert_eq!(scene.runs[0].y, 25. - (10. + (1825. - 443.) / 256.));
    assert_eq!(scene.anchors["empty"], 0.);
    assert_eq!(scene.anchors["pic"], 0.);
    assert_eq!(scene.hit_test(10., 21.), Some(0));
    assert_eq!(scene.hit_test(10., 22.), None);
    assert_eq!(scene.hit_test(20., 22.), Some(0));
    assert_eq!(scene.hit_test(20., 23.), None);
}

#[test]
fn auto_and_fixed_boxes_keep_independent_image_dimensions_and_anchors() {
    let html = b"<body style='margin:0;line-height:20px'>AA\
        <a href=x style='display:inline-block;padding:2px'><img id=pic width=40 height=20 alt=alt></a>\
        <img style='display:block' width=1 height=1 id=pic>";
    let doc = parse([html.as_slice()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for loaded in [false, true] {
        let count = std::cell::Cell::new(0);
        let scene = with_images(&doc, &styles, 60., &|s, _| s.len() as f64 * 10., &|_| {
            count.set(count.get() + 1);
            loaded.then_some(Picture {
                index: 3,
                width: 40,
                height: 20,
            })
        });
        assert_eq!(count.get(), 2);
        assert_eq!(scene.anchors["pic"], 22.);
        assert_eq!(scene.hit_test(43., 43.), Some(0));
        assert_eq!(scene.hit_test(44., 43.), None);
        if loaded {
            let image = scene
                .items
                .iter()
                .find(|i| i.paint == Paint::Image { index: 3 })
                .unwrap();
            assert_eq!((image.bounds.x, image.bounds.y), (2., 22.));
        } else {
            assert_eq!(positions(&scene), [("AA", 0., 0.), ("alt", 2., 22.)]);
        }
    }
}

#[test]
fn percentage_height_bounds_the_link_box_but_preserves_overflow_hits() {
    let page = "<body style='margin:0;line-height:20px'><div style='height:60px'>\
        <a href=x style='display:inline-block;width:50%;height:50%;padding:1px'>A<br>B<br>C</a>D</div>";
    let scene = render(page, 200.);
    assert_eq!(
        scene.items[0].bounds,
        Rect {
            x: 0.,
            y: 0.,
            width: 102.,
            height: 32.
        }
    );
    assert_eq!(scene.hit_test(100., 31.), Some(0));
    assert_eq!(scene.hit_test(100., 32.), None);
    assert_eq!(scene.hit_test(1., 60.), Some(0));
    assert_eq!(scene.height, 61.);
    assert_eq!(scene.runs[3].y, 41.);
}

#[test]
fn inner_trim_keeps_indent_and_queued_boxes_survive_a_failed_fit() {
    let page = "<body style='margin:0;line-height:20px'>\
        <a href=x style='display:inline-block;white-space:preserve nowrap discard-inner;padding:1px'>\n  A\n B\n </a>\
        <a href=y style='display:inline-block;width:20px'>CD</a>";
    for (width, x, y) in [(51., 0., 42.), (52., 32., 21.)] {
        let scene = render(page, width);
        assert_eq!(
            positions(&scene),
            [("  A", 1., 1.), (" B", 1., 21.), ("CD", x, y)]
        );
        assert_eq!(scene.hit_test(31., 41.), Some(0));
        assert_eq!(scene.hit_test(x + 19., y), Some(1));
    }
}

mod replay;
