use super::{InlinePolicy, Length, compute, compute_for_width, compute_with_policy, elements};
use crate::html::parse;

#[test]
fn legacy_and_invalid_viewports_ignore_media_but_preserve_ordinary_rules() {
    let source = "<style>a{width:3px}@media screen{a{width:7px}}
        @media (max-width:0px){a{width:9px}}
        @media (width:0.25px){a{width:11px}}</style><a>";
    let doc = parse([source.as_bytes()], None).unwrap();
    let id = *elements(&doc).last().unwrap();
    let policy = InlinePolicy::default();
    let original = compute(&doc, &|_| None);
    assert_eq!(original, compute_with_policy(&doc, &|_| None, policy));
    assert_eq!(original[&id].width(), Length::Px(3.));
    for width in [-1., f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let (styles, _) = compute_for_width(&doc, &|_| None, policy, width);
        assert_eq!(original, styles);
    }
    for (width, expected) in [(0., 9.), (0.25, 11.), (0.251, 7.), (f64::MAX, 7.)] {
        let (styles, dependent) = compute_for_width(&doc, &|_| None, policy, width);
        assert!(dependent);
        assert_eq!(styles[&id].width(), Length::Px(expected));
    }
}

#[test]
fn a_bound_may_be_a_sum_of_lengths() {
    for (query, [narrow, wide]) in [
        ("screen and (max-width:calc(1120px - 1px))", [true, false]),
        ("(min-width:calc(69em + 1rem))", [false, true]),
        ("(width > calc(1000px + 100px))", [false, true]),
        ("(max-width:calc(50% + 900px))", [false, false]),
    ] {
        let source = format!("<style>@media {query}{{a{{width:7px}}}}</style><a>");
        let doc = parse([source.as_bytes()], None).unwrap();
        let id = *elements(&doc).last().unwrap();
        for (width, holds) in [(1100., narrow), (1120., wide)] {
            let (styles, _) = compute_for_width(&doc, &|_| None, InlinePolicy::default(), width);
            assert_eq!(styles[&id].width() == Length::Px(7.), holds, "{query}");
        }
    }
}

#[test]
fn only_eligible_sheets_can_require_a_new_style_pass() {
    let source = "<style type=text/plain>@media all{a{color:red}}</style>
        <style media='(min-width:9000px)'>@media all{a{color:red}}</style>
        <link rel=stylesheet media='screen and (width:321px)' href=unused>
        <link rel=stylesheet disabled href=unused>
        <link rel=stylesheet integrity=sha256-AAAA href=unused>
        <link rel='stylesheet alternate' href=unused>
        <style>@media (min-width:640px){a{color:red}}</style><a>";
    let doc = parse([source.as_bytes()], None).unwrap();
    for block_elements in [true, false] {
        let policy = InlinePolicy {
            block_elements,
            block_attributes: false,
            ..Default::default()
        };
        let (styles, dependent) = compute_for_width(&doc, &|_| panic!(), policy, 320.);
        assert_eq!(dependent, !block_elements);
        assert!(styles.values().all(|s| s.color != 0xff0000ff));
    }
}

#[test]
fn sheet_order_importance_and_both_policy_bits_survive_nested_blocks() {
    let source = "<style>a{width:1px}</style>
        <link rel=stylesheet media=screen href=directory>
        <style media=all>@media (width:320px){a{width:4px;height:4px;color:green}}
        a{width:5px}</style><a style='height:6px;color:blue'>";
    let doc = parse([source.as_bytes()], None).unwrap();
    let id = *elements(&doc).last().unwrap();
    let sheet = |name: &str| {
        // Only a statement before the rules imports, never one in a block.
        if name == "missing" {
            return None;
        }
        assert_eq!(name, "directory");
        Some(
            "@import 'missing';a{width:2px}
            @media all{@import 'other';@media (max-width:320px){
                a{width:3px;height:3px;color:red!important}}}",
        )
    };
    for (block_elements, block_attributes, width, height) in [
        (false, false, 5., 6.),
        (true, false, 3., 6.),
        (false, true, 5., 4.),
        (true, true, 3., 3.),
    ] {
        let policy = InlinePolicy {
            block_elements,
            block_attributes,
            ..Default::default()
        };
        let (styles, dependent) = compute_for_width(&doc, &sheet, policy, 320.);
        assert!(dependent);
        let a = &styles[&id];
        assert_eq!(
            (a.width(), a.height()),
            (Length::Px(width), Length::Px(height))
        );
        assert_eq!(a.color, 0xff0000ff);
    }
}

#[test]
fn invalid_headers_do_not_activate_rules_or_swallow_balanced_siblings() {
    for header in [
        "@ media all",
        "@/**/media all",
        "@mediax all",
        "@supports (width:red)",
        "@media screen and(width:320px)",
        "@media all (width:320px)",
        "@media (width:320px) junk",
        "@media (min-width:0) and (width:320 px)",
        "@media (max-width:2px) and (width:320px)",
        "@media (width:320px) and (min-width:321px)",
    ] {
        let html = format!("<style>{header}{{a{{color:red}}}}a{{height:1px}}</style><a>");
        let doc = parse([html.as_bytes()], None).unwrap();
        let id = *elements(&doc).last().unwrap();
        let (styles, _) = compute_for_width(&doc, &|_| None, InlinePolicy::default(), 320.);
        assert_eq!(styles[&id].color, 0x000000ff, "{header}");
        assert_eq!(styles[&id].height(), Length::Px(1.), "{header}");
    }
}

#[test]
fn inner_rules_need_both_matches_and_compete_at_their_original_position() {
    let html = "<style>
        a{width:32px}#download{height:16px}
        @media (max-width:800px){
            a{width:48px}
            @media (min-width:600px){a{width:64px;height:64px;color:red}}
            a{color:blue}
        }
        @supports (display:none of it){@media all{a{width:99px}}}
        a{ @media print {width:88px} background:currentcolor }
        </style><a id=download>";
    let doc = parse([html.as_bytes()], None).unwrap();
    let id = *elements(&doc).last().unwrap();
    for (width, expected, color) in [
        (801., 32., 0x000000ff),
        (800., 64., 0x0000ffff),
        (600., 64., 0x0000ffff),
        (599., 48., 0x0000ffff),
    ] {
        let (styles, dependent) =
            compute_for_width(&doc, &|_| None, InlinePolicy::default(), width);
        assert!(dependent);
        let a = &styles[&id];
        assert_eq!(a.width(), Length::Px(expected));
        assert_eq!(a.height(), Length::Px(16.));
        assert_eq!(a.background, color);
    }
}
