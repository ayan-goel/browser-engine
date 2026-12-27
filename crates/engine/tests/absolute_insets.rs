//! The relative card's padding box begins at (13, 23) and spans
//! 120 × 80. All checks use its inner border edges as the basis.
use engine::{
    css, html,
    layout::{Rect, Scene},
    styled,
};

fn layout(body: &str) -> Scene {
    let page = format!(
        "<!doctype html><style>body{{margin:0;font:10px/10px serif}}\
      section{{position:relative;width:100px;height:60px;margin:20px 0 0 10px;\
      padding:10px;border:3px solid}}a{{display:block;position:absolute;background:blue}}</style>{body}"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 240., &|s, _| s.chars().count() as f64 * 5.)
}

fn bounds(scene: &Scene, index: usize) -> [f64; 4] {
    let Rect {
        x,
        y,
        width,
        height,
    } = scene.link_bounds(index).unwrap();
    [x, y, width, height]
}

#[test]
fn badges_use_the_nearest_padding_box_and_keep_the_next_slot() {
    for (css, expected) in [
        (
            "top:4px;right:6px;width:20px;height:10px",
            [107., 27., 20., 10.],
        ),
        (
            "left:25%;bottom:10%;width:50%;height:25%",
            [43., 75., 60., 20.],
        ),
        ("inset:10px 5px 20px 15px", [28., 33., 100., 50.]),
        (
            "inset:0;max-width:30px;max-height:15px",
            [13., 23., 30., 15.],
        ),
        (
            "inset:0;margin:3px;padding:2px;border:1px solid",
            [16., 26., 114., 74.],
        ),
        (
            "top:1em;right:1em;width:30px;height:20px;margin:3px",
            [90., 36., 30., 20.],
        ),
        (
            "left:4px;right:7px;top:2px;bottom:8px;width:20px;height:10px",
            [17., 25., 20., 10.],
        ),
        ("bottom:0;right:0", [118., 93., 15., 10.]),
        (
            "top:calc(50% - 5px);left:calc(100% - 15px)",
            [118., 58., 15., 10.],
        ),
        (
            "left:0;top:-5px;width:50%;height:10px",
            [13., 18., 60., 10.],
        ),
        ("width:50%;height:25%", [23., 33., 60., 20.]),
    ] {
        let page = format!(
            "<section><a id=badge href=x style='{css}'>tag</a></section>\
                          <div id=next style='height:1px'></div>"
        );
        let scene = layout(&page);
        assert_eq!(bounds(&scene, 0), expected, "{css}");
        assert_eq!(scene.anchors["next"], 106., "{css}");
        assert_eq!(
            scene.hit_test(expected[0] + 1., expected[1] + 1.),
            Some(0),
            "{css}"
        );
    }
}

#[test]
fn nested_card_coordinates_survive_outer_displacement() {
    let page = "<section style='left:9px;top:7px'><div style='position:relative;\
        left:5px;top:3px;width:40px;height:30px'>\
        <a href=x style='right:4px;bottom:2px;width:10px;height:8px'></a></div></section>";
    assert_eq!(bounds(&layout(page), 0), [63., 63., 10., 8.]);
}

#[test]
fn positioned_descendants_and_viewport_fixed_links_have_separate_bases() {
    let scene = layout(
        "<section><div style='position:absolute;right:8px;bottom:6px;width:60px;height:40px'>\
       <a href=x style='top:50%;right:5px;width:25%;height:10px'></a>\
       <a href=y style='position:fixed;top:2px;right:4px;width:20px;height:10px'></a></div></section>",
    );
    assert_eq!(bounds(&scene, 0), [105., 77., 15., 10.]);
    assert_eq!(bounds(&scene, 1), [216., 2., 20., 10.]);
    assert_eq!(scene.hit_test_scrolled(220., 3., 70.), Some(1));
    assert_eq!(scene.hit_test_scrolled(110., 8., 70.), Some(0));
    assert_eq!(scene.height, 106.);
}

#[test]
fn clipping_prevents_outside_hits_and_extra_document_height() {
    let scene = layout(
        "<section style='overflow:hidden'><a href=x style='right:-10px;bottom:-20px;\
       width:20px;height:30px'></a></section>",
    );
    assert_eq!(bounds(&scene, 0), [123., 93., 10., 10.]);
    assert_eq!(scene.hit_test(133., 94.), None);
    assert_eq!(scene.hit_test(124., 103.), None);
    assert_eq!(scene.height, 106.);
}

#[test]
fn automatic_margins_distribute_space_between_opposing_insets() {
    for (margin, x, y) in [
        ("auto", 63., 58.),
        ("auto 0 0 auto", 113., 93.),
        ("5px auto", 63., 28.),
    ] {
        let page = format!(
            "<section><a href=x style='width:20px;height:10px;inset:0;margin:{margin}'></a></section>"
        );
        let scene = layout(&page);
        assert_eq!(bounds(&scene, 0), [x, y, 20., 10.], "{margin}");
    }
}

#[test]
fn a_raised_card_does_not_cover_its_own_badge() {
    let scene = layout(
        "<section style='z-index:2;background:red'>\
        <a href=x style='top:0;right:0;width:20px;height:10px'></a></section>\
        <a href=y style='top:23px;left:113px;z-index:1;width:20px;height:20px'></a>",
    );
    assert_eq!(scene.hit_test(114., 24.), Some(0));
    assert_eq!(scene.hit_test(114., 37.), None);
}

#[test]
fn viewport_offsets_ignore_scroll_band_height() {
    let scene = layout(
        "<div style='height:20px'></div>\
        <a href=x style='top:50%;right:25%;width:20px;height:10px'></a>\
        <a href=y style='position:fixed;bottom:3px;left:5px;width:20px;height:10px'></a>",
    );
    assert_eq!(bounds(&scene, 0), [160., 20., 20., 10.]);
    assert_eq!(bounds(&scene, 1), [5., 20., 20., 10.]);
}

#[test]
fn relative_box_is_rebased_when_an_atomic_item_is_placed() {
    let scene = layout(
        "<div style='display:flex;justify-content:end;width:200px'>\
        <div style='width:60px'><div style='width:50px;height:20px;position:relative'>\
        <a href=x style='right:5px;bottom:2px;width:10px;height:8px'></a></div></div></div>",
    );
    assert_eq!(bounds(&scene, 0), [175., 10., 10., 8.]);
}

#[test]
fn empty_and_enormous_insets_are_finite() {
    for left in [
        "16777215px",
        "16777216px",
        "16777217px",
        "1e300%",
        "-1e300rem",
    ] {
        let scene = layout(&format!(
            "<a href=x style='left:{left};top:2px;width:5px;height:6px'></a>"
        ));
        let x = bounds(&scene, 0)[0];
        assert!(x.abs() <= 16777216., "{left} {x}");
    }
    let scene = layout("<section><a href=x style='inset:70px 80px'></a></section>");
    assert!(scene.links.is_empty());
    assert_eq!(scene.height, 106.);
}
