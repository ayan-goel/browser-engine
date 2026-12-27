//! Synthetic cards and a 120 × 60 picture in a 320 px column. The
//! first link fragment measures the outer box, including any padding.
use engine::{
    css, html,
    layout::{Paint, Rect, Scene},
    styled::{self, Picture},
};

fn layout(body: &str, decoded: bool) -> Scene {
    let html = format!("<!doctype html><body style='margin:0'>{body}");
    let doc = html::parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let picture = Picture {
        index: 0,
        width: 120,
        height: 60,
    };
    styled::with_images(&doc, &styles, 320., &|s, _| s.len() as f64 * 8., &|_| {
        decoded.then_some(picture)
    })
}

fn size(markup: &str, decoded: bool) -> (f64, f64) {
    let scene = layout(&format!("<a href=x>{markup}</a>"), decoded);
    let Rect { width, height, .. } = scene.link_bounds(0).unwrap();
    (width, height)
}

fn image(css: &str, decoded: bool) -> (f64, f64) {
    size(&format!("<img src=p style='display:block;{css}'>"), decoded)
}

#[test]
fn declared_and_natural_ratios_have_distinct_lifetimes() {
    for (css, before, after) in [
        ("width:120px;aspect-ratio:1", (120., 120.), (120., 120.)),
        ("width:120px;aspect-ratio:auto 1", (120., 120.), (120., 60.)),
        (
            "width:120px;aspect-ratio:3 / 2 auto",
            (120., 80.),
            (120., 60.),
        ),
        ("height:90px;aspect-ratio:16/9", (160., 90.), (160., 90.)),
        (
            "width:150px;height:50px;aspect-ratio:2",
            (150., 50.),
            (150., 50.),
        ),
        (
            "width:50%;aspect-ratio:16/9;padding:8px;border:2px solid",
            (180., 110.),
            (180., 110.),
        ),
        (
            "width:50%;aspect-ratio:16/9;padding:8px;border:2px solid;box-sizing:border-box",
            (160., 90.),
            (160., 90.),
        ),
        (
            "width:50%;aspect-ratio:auto 1/2;padding:8px;border:2px solid;box-sizing:border-box",
            (160., 300.),
            (160., 90.),
        ),
    ] {
        assert_eq!(image(css, false), before, "before {css}");
        assert_eq!(image(css, true), after, "after {css}");
    }
}

#[test]
fn limits_resolve_the_declared_side_before_transfer() {
    for (css, expected) in [
        ("aspect-ratio:1", (120., 120.)),
        ("aspect-ratio:1;width:100%;max-width:80px", (80., 80.)),
        ("aspect-ratio:1;width:100%;max-height:80px", (320., 80.)),
        ("aspect-ratio:1;height:90px;max-width:50px", (50., 90.)),
        ("aspect-ratio:2/1;height:90px;max-height:40px", (80., 40.)),
        ("aspect-ratio:16/9;max-width:80px", (80., 45.)),
        ("aspect-ratio:16/9;max-height:45px", (80., 45.)),
    ] {
        assert_eq!(image(css, true), expected, "{css}");
    }
}

#[test]
fn a_square_crop_still_uses_the_original_bitmap_shape() {
    let scene = layout(
        "<img src=p style='display:block;width:80px;aspect-ratio:1;object-fit:cover'>",
        true,
    );
    let picture = scene
        .items
        .iter()
        .find_map(|item| match item.paint {
            Paint::FittedImage { destination, .. } => Some(destination),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        (picture.x, picture.width, picture.height),
        (-40., 160., 80.)
    );
}

#[test]
fn cards_respect_content_and_minimum_overrides() {
    for (css, expected) in [
        ("width:120px;aspect-ratio:1", (120., 125.)),
        ("height:90px;aspect-ratio:16/9", (160., 90.)),
        ("aspect-ratio:1", (320., 320.)),
        ("width:80px;aspect-ratio:1;min-height:0", (80., 80.)),
        ("width:80px;aspect-ratio:1;overflow:hidden", (80., 80.)),
        ("width:80px;aspect-ratio:1;overflow:clip", (80., 125.)),
        ("width:80px;aspect-ratio:1;max-height:100px", (80., 100.)),
        ("aspect-ratio:16/9;max-height:45px", (80., 45.)),
    ] {
        let markup = format!(
            "<div style='background:red;{css}'><section style='height:125px'></section></div>"
        );
        assert_eq!(size(&markup, false), expected, "{css}");
    }
}

#[test]
fn percentages_and_following_links_use_the_reserved_box() {
    let scene = layout(
        "<div style='width:50%;aspect-ratio:2'>\
        <a href=x style='display:block;height:50%;background:blue'></a></div>\
        <a id=end href=y style='display:block;height:20px;background:red'></a>",
        false,
    );
    assert_eq!(scene.anchors["end"], 80.);
    assert_eq!(scene.hit_test(10., 39.), Some(0));
    assert_eq!(scene.hit_test(10., 40.), None);
    assert_eq!(scene.hit_test(10., 80.), Some(1));
}

#[path = "aspect_ratio/controls.rs"]
mod controls;
