//! Boundary and context checks for the preferred ratio.
use super::*;

#[test]
fn invalid_and_degenerate_values_resolve_differently() {
    for bad in [
        "-2",
        "2/-1",
        "1px",
        "2 /",
        "auto auto",
        "2/1/3",
        "2 3",
        "1 / 2 plus",
    ] {
        assert_eq!(
            image(
                &format!("width:80px;aspect-ratio:1;aspect-ratio:{bad}"),
                true
            ),
            (80., 80.),
            "{bad}"
        );
    }
    for default in [
        "auto",
        "0",
        "1/0",
        "0 / 0",
        "unset",
        "initial",
        "1e300/1e-300",
    ] {
        assert_eq!(
            image(
                &format!("width:80px;aspect-ratio:1;aspect-ratio:{default}"),
                true
            ),
            (80., 40.),
            "{default}"
        );
    }
    assert_eq!(
        image("width:80px;--r:4 / 3;aspect-ratio:var(--r)", true),
        (80., 60.)
    );
    for (n, expected) in [
        (16_777_215, 16_777_215.),
        (16_777_216, 16_777_216.),
        (16_777_217, 16_777_216.),
    ] {
        assert_eq!(
            image(&format!("height:1px;aspect-ratio:{n}"), true),
            (expected, 1.)
        );
    }
}

#[test]
fn final_item_width_sets_height_in_flex_grid_and_normal_lines() {
    for display in ["flex", "grid", "inline", "table-cell"] {
        let markup = format!(
            "<div style='display:{display};align-items:start'>\
            <img width=80 style='aspect-ratio:1' src=p></div>"
        );
        let scene = layout(&markup, true);
        let rect = scene
            .items
            .iter()
            .find(|i| i.paint == Paint::Image { index: 0 })
            .unwrap()
            .bounds;
        assert_eq!((rect.width, rect.height), (80., 80.), "{display}");
    }
}

#[test]
fn inherit_is_explicit_and_resets_restore_the_natural_shape() {
    for (rule, height) in [
        ("inherit", 80.),
        ("unset", 40.),
        ("initial", 40.),
        ("auto", 40.),
    ] {
        let page = format!(
            "<div style='aspect-ratio:1'><img style='display:block;width:80px;aspect-ratio:{rule}'></div>"
        );
        let scene = layout(&page, true);
        let item = scene
            .items
            .iter()
            .find(|i| i.paint == Paint::Image { index: 0 })
            .unwrap();
        assert_eq!(item.bounds.height, height, "{rule}");
    }
}

#[test]
fn a_ratio_box_stops_margins_joining_through_it() {
    let scene = layout(
        "<section><div id=box style='margin:10px 0;width:60px;aspect-ratio:2'></div>\
        <div id=below style='height:10px;margin-top:15px'></div></section>",
        false,
    );
    assert_eq!(scene.anchors["box"], 10.);
    assert_eq!(scene.anchors["below"], 55.);
}

#[test]
fn a_reserved_image_keeps_its_hit_box_without_ink() {
    let source = "<a href=x><img src=p width=60 height=30 style='display:block;\
         height:auto;aspect-ratio:auto 1'></a>";
    let before = layout(source, false);
    assert_eq!(before.hit_test(50., 59.), Some(0));
    assert_eq!(before.hit_test(50., 60.), None);
    let after = layout(source, true);
    assert_eq!(after.hit_test(50., 29.), Some(0));
    assert_eq!(after.hit_test(50., 30.), None);
}
