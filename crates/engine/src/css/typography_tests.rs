use super::{Display, WhiteSpace::*, tests::style};

#[test]
fn size_uses_parent_and_root_with_independent_line_metrics() {
    let page = "<html style='font-size:1.25rem'><body style='font-size:150%'>
        <div style='line-height:1.5; font-size:.5em'>
        <span id=x style='font-size:2rem'></span>
        <span id=y style='font-size:2em'></span></div></body>";
    let x = style(page, "x");
    assert_eq!(x.font.size, 40.);
    assert_eq!(x.line_height, 60.);
    assert_eq!(style(page, "y").font.size, 30.);
}

#[test]
fn percentage_and_length_line_heights_inherit_pixels() {
    for height in ["125%", "1.25em", "25px", "1.5625rem"] {
        let html = format!(
            "<div style='line-height:{height}; font-size:20px'>
            <b id=x style='font-size:50%'></b></div>"
        );
        let b = style(&html, "x");
        assert_eq!(b.font.size, 10.);
        assert_eq!(b.line_height, 25.);
    }
}

#[test]
fn defaults_and_overrides_for_links_and_text() {
    let page = "<a id=x href=next><b id=b></b></a><a id=y></a>
        <pre id=p><i id=i style='font-family:Georgia; white-space:normal'></i></pre>
        <h1 id=h>Heading</h1><a href=next id=z style='color:green;text-decoration:none'>";
    let a = style(page, "x");
    assert_eq!(a.font.size, 16.);
    assert_eq!(a.line_height, 18.);
    assert_eq!(a.color, 0x0000eeff);
    assert!(a.underline);
    assert!(style(page, "b").underline);
    assert!(!style(page, "y").underline);
    assert!(!style(page, "z").underline);
    assert_eq!(style(page, "z").color, 0x008000ff);
    let pre = style(page, "p");
    assert!(pre.white_space() == Pre && pre.font.is_monospace());
    let i = style(page, "i");
    assert!(i.font.italic && i.white_space() == Normal && !i.font.is_monospace());
    let h = style(page, "h");
    assert_eq!(h.display, Display::Block);
    assert!(h.font.bold);
    assert_eq!(h.font.size, 32.);
}

#[test]
fn invalid_values_cannot_erase_valid_text_declarations() {
    let page = r#"<!doctype html><style>div {font:bogus; font-family:"Unknown", 'Menlo', serif;
        font-size:12px; font-size:1e500px; font-size:-2em; font-size:20;
        font-weight:600; font-weight:1001; font-style:italic; white-space:pre;
        line-height:18px; line-height:-1; text-decoration:underline}</style>
        <div id=x><span id=y style="font-weight:initial; font-family:serif; font-style:normal;
        line-height:normal; font-size:initial; white-space:unset"></span></div>"#;
    let x = style(page, "x");
    assert_eq!(x.font.size, 12.);
    assert!(
        x.font.bold
            && x.font.is_monospace()
            && x.font.italic
            && x.underline
            && x.white_space() == Pre
    );
    assert_eq!(x.line_height, 18.);
    let y = style(page, "y");
    assert!(!y.font.bold && !y.font.is_monospace() && !y.font.italic && y.white_space() == Pre);
    assert_eq!(y.line_height, 18.);
}

#[test]
fn overflowing_relative_sizes_remain_finite() {
    let page = "<div id=x style='font-size:1e308em;line-height:1e308'>";
    let x = style(page, "x");
    assert!(x.font.size.is_finite() && x.line_height.is_finite());
}

#[test]
fn calculated_line_height_freezes_the_winning_font_sizes_before_inheritance() {
    let page = "<html id=root style='line-height:calc(1rem + 25%);font-size:20px'>
        <style>div {line-height:CALC(-1em + 2ex + 1REM + 50% - -2px)!important}</style>
        <div id=x style='line-height:3;font-size:12px'>
        <span id=y style='font-size:30px'><b id=z style='line-height:inherit;font-size:10px'></b>
        <i id=a style='line-height:initial'></i></span></div>";
    assert_eq!(style(page, "root").line_height, 25.);
    for id in ["x", "y", "z"] {
        assert_eq!(style(page, id).line_height, 28., "{id}");
    }
    assert_eq!(style(page, "a").line_height, 34.);
}

#[test]
fn calculated_line_height_clamps_after_adding_signed_percentages() {
    for (args, expected) in [
        ("-10px + 125%", 15.),
        ("-50% + 16px", 6.),
        ("5px - 100%", 0.),
        ("-1em", 0.),
        ("1em", 20.),
        ("0.5%", 0.1),
        ("1e308em + 1e308rem + 1e308%", f64::MAX),
        ("-1e308em - 1e308rem - 1e308%", 0.),
    ] {
        let page =
            format!("<div id=x style='font-size:20px;line-height:17px;line-height:calc({args})'>");
        assert_eq!(style(&page, "x").line_height, expected, "{args}");
    }
}

#[path = "../../tests/wpt/line_cases.rs"]
mod line_cases;

#[test]
fn pinned_line_height_declarations_before_cascade() {
    // The cascade alone cannot distinguish parser rejection from a valid
    // declaration whose value happens to equal the previous height.
    let mut accepted = 0;
    for case in line_cases::cases() {
        let css = format!("line-height:{}", case.input);
        let count = super::declaration::declarations(&css).len();
        case.check_calculation();
        let expected_acceptance = !matches!(case.reference, line_cases::Reference::Invalid);
        assert_eq!(
            count,
            usize::from(expected_acceptance),
            "{}:{} {css}",
            case.file,
            case.line
        );
        accepted += count;
    }
    assert_eq!(accepted, 23);
}

#[path = "../../tests/wpt/white_space_cases.rs"]
mod white_space_cases;

#[test]
fn pinned_white_space_declarations_before_cascade() {
    let mut accepted = 0;
    let mut invalid = 0;
    for case in white_space_cases::cases() {
        let expected = if case.reference.is_none() {
            invalid += 1;
            0
        } else {
            accepted += 1;
            1
        };
        // Review acceptance changes even when the cascade keeps the prior state.
        let css = format!("white-space:{}", case.input);
        let count = super::declaration::declarations(&css).len();
        assert_eq!(count, expected, "{}:{} {css}", case.file, case.line);
    }
    assert_eq!((accepted, invalid), (54, 18));
}

#[test]
fn whitespace_requires_one_complete_supported_combination() {
    use super::declaration::declarations;
    for value in [
        "collapse collapse",
        "wrap wrap",
        "preserve preserve",
        "pre-wrap wrap",
        "pre-wrap nowrap",
        "wrap preserve wrap",
        "preserve collapse",
        "nowrap nowrap",
        "pre wrap",
        "pre-line wrap",
        "preserve-breaks preserve-breaks",
        "wrap preserve-breaks nowrap",
        "pre-line discard-before",
        "preserve-breaks collapse",
        "nowrap preserve wrap",
        "normal collapse",
        "collapse nowrap collapse",
        "nowrap wrap",
        "nowrap initial",
        "no/**/wrap",
        "collapse inherit",
        "wrap discard-before discard-before",
        "preserve-wrap",
        "wrapcollapse",
    ] {
        let css = format!("white-space:{value}!important");
        assert!(declarations(&css).is_empty(), "{css}");
    }
    let page = r"<style>div{white-space:noWrap/**/p\72 eserve!important}</style>
        <div style='white-space:wrap'><i id=a></i>
        <i id=b style='white-space:colla\70 se WRAP'></i>
        <i id=c style='white-space:unset'></i></div>";
    assert_eq!(style(page, "a").white_space(), Pre);
    assert_eq!(style(page, "b").white_space(), Normal);
    assert_eq!(style(page, "c").white_space(), Pre);
}

#[test]
fn nowrap_inherits_and_resets_both_components() {
    let page = r"<style>div{white-space:no\77 rap/**/COLLAPSE!important}</style>
        <div id=x style='white-space:normal'><b id=a></b>
        <pre id=b style='white-space:inherit'></pre>
        <i id=c style='white-space:initial'></i>
        <i id=d style='white-space:unset'></i>
        <i id=e style='white-space:pre;white-space:collapse N\6f Wrap'></i>
        <i id=f style='white-space:nowrap;white-space:preserve wrap nowrap!important'></i></div>";
    for id in ["x", "a", "b", "d", "e", "f"] {
        assert_eq!(style(page, id).white_space(), NoWrap, "{id}");
    }
    assert_eq!(style(page, "c").white_space(), Normal);
}

#[test]
fn pre_line_cascades_as_one_mode_through_preformatted_defaults() {
    let page = r"<style>div{white-space:WRAP/**/p\72 eserve-breaks!important}</style>
        <div id=x style='white-space:normal'><b id=a></b>
        <pre id=b style='white-space:inherit'></pre>
        <i id=c style='white-space:initial'></i>
        <i id=d style='white-space:unset'></i>
        <i id=e style='white-space:pre;white-space:PrE-\6c ine'></i>
        <i id=f style='white-space:preserve-breaks nowrap wrap!important'></i>
        <pre id=g></pre></div>";
    for id in ["x", "a", "b", "d", "e", "f"] {
        assert_eq!(style(page, id).white_space(), PreLine, "{id}");
    }
    assert_eq!(style(page, "c").white_space(), Normal);
    assert_eq!(style(page, "g").white_space(), Pre);
}

#[test]
fn pre_wrap_cascades_as_one_inherited_mode() {
    let page = r"<style>div{white-space:WRAP/**/p\72 eserve!important}</style>
        <div id=x style='white-space:normal'><b id=a></b>
        <pre id=b style='white-space:inherit'></pre>
        <i id=c style='white-space:initial'></i>
        <i id=d style='white-space:unset'></i>
        <i id=e style='white-space:pre;white-space:PrE-\77 rap'></i>
        <i id=f style='white-space:preserve discard-after!important'></i></div>";
    for id in ["x", "a", "b", "d", "e", "f"] {
        assert_eq!(style(page, id).white_space(), PreWrap, "{id}");
    }
    assert!(PreWrap.wraps() && !PreWrap.collapses());
    assert_eq!(style(page, "c").white_space(), Normal);
}
