use engine::{
    css, html,
    image::Images,
    layout::{Rect, Scene},
    paint::{PaintError, Painter, View},
    styled,
};

fn layout(source: &str, width: f64) -> Scene {
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let painter = Painter::new().unwrap();
    styled::layout(&doc, &styles, width, &painter.line_measure())
}

fn link(value: &str) -> Rect {
    let page = format!(
        "<style>body{{margin:0}}a{{display:block;margin:8px;width:8px;height:4px;\
        background:red;transform:translate(1px,1px);transform:{value}}}</style>\
        <a href=next></a>"
    );
    layout(&page, 64.).link_bounds(0).unwrap()
}

#[test]
fn basic_transforms() {
    // The reference box spans (8,8) to (16,12), centered on (12,10).
    // Invalid declarations keep the earlier one-pixel offset on both axes.
    let fallback = [9., 9., 8., 4.];
    let base = [8., 8., 8., 4.];
    let cases = [
        ("none", base),
        ("initial", base),
        ("unset", base),
        ("translate(0)", base),
        ("translate(3px)", [11., 8., 8., 4.]),
        ("translate(50%,-25%)", [12., 7., 8., 4.]),
        ("translateX(-2px)", [6., 8., 8., 4.]),
        ("translateY(2PX)", [8., 10., 8., 4.]),
        ("translateX(-25%)", [6., 8., 8., 4.]),
        ("translateY(50%)", [8., 10., 8., 4.]),
        ("scale(2)", [4., 6., 16., 8.]),
        ("scale(.5, 2)", [10., 6., 4., 8.]),
        ("scaleX(1.5)", [6., 8., 12., 4.]),
        ("SCALEY(.5)", [8., 9., 8., 2.]),
        ("translateX(2px) scale(2)", [6., 6., 16., 8.]),
        ("scale(2) translateX(2px)", [8., 6., 16., 8.]),
        ("scaleY(2) translate(50%,25%)", [12., 8., 8., 8.]),
        ("translate(1px,2px)translateX(50%)", [13., 10., 8., 4.]),
        ("translate(0,-.5px) scaleX(.5)", [10., 7.5, 4., 4.]),
        (
            "translateY(25%) scale(2, .5) translateX(25%)",
            [8., 10., 16., 2.],
        ),
        // A turn is left out and the rest of the list still applies.
        ("rotate(90deg)", base),
        ("translate(2px) skew(1deg)", [10., 8., 8., 4.]),
        ("translate3d(2px,1px,0)", [10., 9., 8., 4.]),
        ("scaleY(-1)", fallback),
        ("scale(2 3)", fallback),
        ("scaleX(1,2)", fallback),
        ("scale(2px)", fallback),
        ("scale(1e999)", fallback),
        ("translate(2)", fallback),
        ("translate(2em)", fallback),
        ("translateY(2px,)", fallback),
        ("translate(1px,2px,3px)", fallback),
        ("translate()", fallback),
        ("translate(2px 3px)", fallback),
        ("none scale(2)", fallback),
        ("scale(2) garbage", fallback),
    ];
    let mut failed = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (value, expected) in cases {
        assert!(seen.insert(value));
        let r = link(value);
        if [r.x, r.y, r.width, r.height] != expected {
            failed.push((value, r, expected));
        }
    }
    assert_eq!(seen.len(), 36);
    println!(
        "Local basic_transforms selected=36 passed={} failed={} skipped=0",
        36 - failed.len(),
        failed.len()
    );
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn limits_are_inclusive_and_reject_the_whole_value() {
    for n in [15, 16, 17] {
        assert_eq!(
            link(&"translateX(1px)".repeat(n)).x,
            if n <= 16 { 8. + n as f64 } else { 9. }
        );
    }
    for n in [255, 256, 257] {
        let value = format!("translateX(3px{})", " ".repeat(n - 3));
        assert_eq!(link(&value).x, if n <= 256 { 11. } else { 9. });
    }
    for (value, width) in [
        ("scale(.0625)", 0.5),
        ("scale(.125)", 1.),
        ("scale(15)", 120.),
        ("scale(4) scale(4)", 128.),
        ("scale(17)", 8.),
        ("scale(8) scale(3) scale(.5)", 8.),
    ] {
        assert_eq!(link(value).width, width, "{value}");
    }
}

#[test]
fn a_box_scaled_to_nothing_is_hidden() {
    for value in ["scale(0)", "translate(2px) scaleX(0)", "scale(.01)"] {
        let page = format!("<a href=x style='display:block;height:4px;transform:{value}'>x</a>");
        let scene = layout(&page, 64.);
        assert!(
            scene.runs.is_empty() && scene.hit_test(4., 2.).is_none(),
            "{value}"
        );
    }
}

#[test]
fn nested_targets_keep_their_owner_and_the_next_slot_is_unmoved() {
    let scene = layout(
        "<style>body{margin:0}div{width:12px;height:8px;padding:1px;\
        border:1px solid black;transform:translate(50%,100%)}\
        a{display:block;width:4px;height:4px;background:red;transform:inherit}</style>\
        <section id=first></section><div id=outer><a href=x id=inner><span id=first></span></a>\
        </div><section id=next></section>",
        80.,
    );
    assert_eq!(scene.anchors["first"], 0.);
    assert_eq!(scene.anchors["outer"], 14.);
    assert_eq!(scene.anchors["inner"], 18.);
    assert_eq!(scene.anchors["next"], 12.);
    assert_eq!(scene.height, 24.);
    assert_eq!(scene.hit_test(2., 2.), None);
    assert_eq!(scene.hit_test(12., 18.), Some(0));
    assert_eq!(scene.hit_test(16., 18.), None);
    assert_eq!(scene.hit_test_scrolled(12., 8., 10.), Some(0));
}

#[path = "basic_transforms/replay.rs"]
mod replay;

#[test]
fn a_transformed_transparent_block_link_owns_its_empty_space() {
    let scene = layout(
        "<body style='margin:0'><a href=next style='display:block;width:10px;\
        height:8px;transform:translate(8px,8px)'></a>",
        80.,
    );
    assert_eq!(scene.hit_test(7., 9.), None);
    assert_eq!(scene.hit_test(8., 8.), Some(0));
    assert_eq!(scene.hit_test(18., 9.), None);
}

#[test]
fn auto_height_and_percent_width_resolve_again_on_resize() {
    let page = "<body style='margin:0'><div style='width:50%;transform:translate(50%,100%)'>\
        <a href=x style='display:block;height:6px;background:red'></a></div>\
        <section id=next></section>";
    for width in [80., 64., 80.] {
        let scene = layout(page, width);
        let bounds = scene.link_bounds(0).unwrap();
        assert_eq!(bounds.x, width / 4.);
        assert_eq!((bounds.y, bounds.height), (6., 6.));
        assert_eq!(scene.anchors["next"], 6.);
        assert_eq!(scene.height, 12.);
    }
}

#[test]
fn source_order_and_importance_survive_overlap_and_background_resets() {
    fn require_send<T: Send>() {}
    require_send::<css::Computed>();
    let scene = layout(
        "<style>body{margin:0}a{display:block;width:20px;height:10px;background:blue}\
        #last{transform:translate(10px,-10px)!important;background:red}</style>\
        <a href=first></a><a href=last id=last style='transform:none'></a>",
        64.,
    );
    assert_eq!(scene.links, ["first", "last"]);
    assert_eq!(scene.hit_test(9., 5.), Some(0));
    assert_eq!(scene.hit_test(10., 5.), Some(1));
    assert_eq!(scene.hit_test(20., 5.), Some(1));
    assert_eq!(scene.hit_test(0., 15.), None);
    assert_eq!(scene.height, 20.);
}
