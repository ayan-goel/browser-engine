use super::{Computed, Length, compute};
use crate::html::{NodeKind, parse};
use Length::*;

fn link(source: &str) -> Computed {
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = compute(&doc, &|_| None);
    let (id, _) = styles
        .iter()
        .find(|(id, _)| matches!(&doc.get(**id).unwrap().kind, NodeKind::Element { name, .. } if name == "a"))
        .unwrap();
    styles[id].clone()
}

fn declared(style: &str) -> Computed {
    link(&format!("<!doctype html><a style='{style}'>"))
}

#[test]
fn initial_and_absent_limits_keep_ordinary_storage() {
    let plain = declared("");
    for style in [
        "min-width:auto",
        "max-width:none",
        "min-height:initial",
        "max-height:unset",
        "max-width:10px;max-width:none",
        // Unsupported values must fail before reaching the cascade.
        "max-width:auto",
        "min-width:none",
        "max-width:-1px",
        "max-width:10",
        "max-width:10px 20px",
        "max-width:min(10px,)",
        "min-width:min-content",
        "max-width:fit-content",
        "max-width:calc(10px * 2)",
        "min-width:revert",
        "max-inline-size:10px 20px",
        "max-inline-depth:10px",
        "min-depth:10px",
        "min-depth:var(--missing)",
    ] {
        assert!(declared(style) == plain, "{style}");
        assert!(declared(style).effects().is_none(), "{style}");
    }
}

#[test]
fn bounds_resolve_percentages_only_against_a_known_basis() {
    let style = declared(
        "font-size:10px;min-width:2em;max-width:calc(50% - 1em);\
         min-height:25%;max-height:calc(50% + 5px)",
    );
    let wide = style.width_range(Some(200.));
    assert_eq!((wide.min, wide.max), (20., 90.));
    // A zero basis clamps the maximum before the minimum wins.
    let narrow = style.width_range(Some(0.));
    assert_eq!((narrow.min, narrow.max), (20., 20.));
    let cyclic = style.width_range(None);
    assert_eq!((cyclic.min, cyclic.max), (20., f64::INFINITY));
    let tall = style.height_range(200., Some(100.));
    assert_eq!((tall.min, tall.max), (25., 55.));
    let auto = style.height_range(200., None);
    assert_eq!((auto.min, auto.max), (0., f64::INFINITY));
}

#[test]
fn border_box_limits_convert_once_and_floor_at_zero() {
    let style = declared(
        "box-sizing:border-box;padding:10% 5px;border:2px solid;\
         min-width:8px;max-width:50px;max-height:60px",
    );
    let wide = style.width_range(Some(100.));
    assert_eq!((wide.min, wide.max), (0., 36.));
    // Vertical percentage padding follows the containing width.
    assert_eq!(style.height_range(100., None).max, 36.);
    assert_eq!(style.height_range(400., None).max, 0.);
}

#[test]
fn inheritance_is_explicit_and_keeps_percentages() {
    let parent = "<main style='max-width:50%;min-height:3em;font-size:10px'>";
    let implicit = link(&format!("{parent}<a>"));
    assert!(implicit.limits().is_none());
    let style = link(&format!(
        "{parent}<a style='font-size:20px;max-width:inherit;min-height:inherit;min-width:inherit'>"
    ));
    assert_eq!(style.width_range(Some(80.)).max, 40.);
    // Font units were fixed on the parent before inheritance.
    assert_eq!(style.height_range(80., None).min, 30.);
    assert!(style.auto_min_width());
    assert!(!declared("min-width:0").auto_min_width());
}

#[test]
fn image_attributes_lose_to_every_author_choice() {
    let image = |style: &str| {
        let html = format!("<img width=' 40 ' height=20 style='{style}'>");
        let doc = parse([html.as_bytes()], None).unwrap();
        let styles = compute(&doc, &|_| None);
        styles
            .values()
            .find(|s| s.width() != Auto || s.height() != Auto)
            .map(|s| (s.width(), s.height()))
    };
    assert_eq!(image(""), Some((Px(40.), Px(20.))));
    assert_eq!(image("height:auto"), Some((Px(40.), Auto)));
    assert_eq!(image("width:50%"), Some((Percent(50.), Px(20.))));
    assert_eq!(image("width:initial;height:unset"), None);
    assert_eq!(image("width:nonsense"), Some((Px(40.), Px(20.))));
    // Other elements never read these attributes.
    let other = link("<a width=40 height=20>");
    assert_eq!((other.width(), other.height()), (Auto, Auto));
}

#[test]
fn query_width_waits_for_every_limit() {
    let width = |style: &str, basis| declared(style).query_width(basis);
    assert_eq!(width("width:80px;max-width:50px", None), Some(50.));
    assert_eq!(width("width:80px;max-width:50%", None), None);
    assert_eq!(width("width:80px;max-width:50%", Some(100.)), Some(50.));
    assert_eq!(width("width:80px;min-width:calc(100% + 1px)", None), None);
    assert_eq!(width("max-width:50px", Some(100.)), None);
}

#[test]
fn logical_limits_use_the_existing_physical_slots() {
    let logical =
        declared("max-inline-size:10px;min-inline-size:4%;max-block-size:3em;min-block-size:7px");
    let physical = declared("max-width:10px;min-width:4%;max-height:3em;min-height:7px");
    assert!(logical == physical);
    assert_eq!(declared("max-inline-size:10px").width_range(None).max, 10.);
}

#[test]
fn responsive_limits_keep_the_declared_size_and_wait_for_a_basis() {
    let card =
        declared("width:220px;max-width:min(80% - 10px,160px);min-height:clamp(20px,50%,60px)");
    assert_eq!(card.width(), Px(220.));
    assert!(card.percent_max_width());
    assert_eq!(card.query_width(None), None);
    assert_eq!(card.query_width(Some(100.)), Some(70.));
    assert_eq!(card.query_width(Some(240.)), Some(160.));
    assert_eq!(card.height_range(200., None).min, 0.);
    assert_eq!(card.height_range(200., Some(80.)).min, 40.);
    assert_eq!(
        declared("max-width:min(10px,20px)").width_range(None).max,
        10.
    );
    assert_eq!(declared("max-width:min(1px,2px)").width_range(None).max, 1.);
}

#[test]
fn conflicting_comparisons_preserve_the_minimum_and_variable_priority() {
    let card =
        declared("--gap:8px;min-inline-size:max(45px,50% - var(--gap));max-width:min(30px,100%)");
    let range = card.width_range(Some(160.));
    assert_eq!((range.min, range.max), (72., 72.));
    let reset = declared("max-width:15px;max-width:clamp(1px,var(--missing),2px)");
    assert!(reset.effects().is_none());
    let inherited = link(
        "<div style='font-size:10px;max-width:min(12em,75%)'><a style='font-size:20px;max-width:inherit'>",
    );
    assert_eq!(inherited.width_range(Some(240.)).max, 120.);
    assert_eq!(inherited.width_range(Some(80.)).max, 60.);
}
