use super::*;

#[test]
fn parent_content_edge_limits_the_border_box_even_with_overflowing_siblings() {
    let scene = layout(
        "<body style='margin:0'><section style='height:20px;padding:3px;border:1px solid black'>\
        <a href=go style='display:block;position:sticky;top:2px;margin-bottom:2px;\
        height:4px;border:1px solid blue;background:red'></a>\
        <div style='height:60px;background:green'></div></section><div id=next style='height:80px'></div>",
    );
    // The parent's content ends at 24. Leave two pixels below the
    // six-pixel border box, despite the overflowing 60-pixel sibling.
    assert_eq!(scene.anchors["next"], 28.);
    assert_eq!(scene.height, 108.);
    assert_eq!(scene.link_bounds(0).unwrap().y, 4.);
    for (scroll, top) in [(2., 2.), (13.75, 2.), (14., 2.), (15.5, 0.5)] {
        assert_eq!(scene.hit_test_scrolled(4., top - 0.01, scroll), None);
        assert_eq!(scene.hit_test_scrolled(4., top, scroll), Some(0));
        assert_eq!(scene.hit_test_scrolled(4., top + 5.99, scroll), Some(0));
        assert_eq!(scene.hit_test_scrolled(4., top + 6., scroll), None);
    }
}

#[test]
fn multiple_containing_blocks_resolve_independently_in_one_scene() {
    let scene = layout(
        "<style>body{margin:0}a{display:block;position:sticky;top:0;height:4px;background:blue}</style>\
        <a href=outer></a><section><a href=inner></a><div style='height:10px'></div></section>\
        <div style='height:40px'></div>",
    );
    assert_eq!(scene.links, ["outer", "inner"]);
    // The inner box reaches its last document row at 18, while the
    // earlier outer header stays on the screen until row 58.
    for (scroll, hit) in [(2., 0), (4., 1), (16.5, 1), (18., 0), (24., 0), (4., 1)] {
        assert_eq!(scene.hit_test_scrolled(10., 0., scroll), Some(hit));
    }
}

#[test]
fn gradient_and_top_survive_independent_resets() {
    let scene = layout(
        "<body style='margin:0'><a href=go style='display:block;position:sticky;\
         background:green;top:5px;background:linear-gradient(red,blue);\
         top:initial;top:1px;height:2px'></a><div style='height:100px'></div>",
    );
    let mut painter = Painter::new().unwrap();
    let view = View {
        width: 1,
        height: 4,
        scale: 1.,
        scroll: 12.5,
        focus: None,
    };
    let pixels = painter.render(&scene, &Images::default(), view).unwrap();
    assert_eq!(
        pixels,
        [[255; 4], [191, 0, 64, 255], [64, 0, 191, 255], [255; 4]].concat()
    );
    assert_eq!(scene.hit_test_scrolled(0., 1., view.scroll), Some(0));
}
