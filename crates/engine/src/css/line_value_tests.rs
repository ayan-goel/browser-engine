use super::{Computed, LineHeight::*, tests::style};

#[test]
fn computed_line_height_survives_font_changes_and_css_wide_keywords() {
    assert_eq!(Computed::default().computed_line_height(), Normal);
    for (css, computed, resized) in [
        ("NoRmAl", Normal, 23.),
        ("1.2", Factor(1.2), 24.),
        ("calc(0.6 * 2)", Factor(1.2), 24.),
        ("48px", Px(48.), 48.),
        ("120%", Px(48.), 48.),
        ("calc(1em + 20%)", Px(48.), 48.),
    ] {
        let html = format!(
            "<html id=root style='line-height:{css};font-size:40px'>
            <body style='font-size:20px'>
            <i id=a></i><i id=b style='line-height:inherit'></i>
            <i id=c style='line-height:initial'></i><i id=d style='line-height:unset'></i>"
        );
        for (id, value, px) in [
            ("root", computed, if computed == Normal { 47. } else { 48. }),
            ("a", computed, resized),
            ("b", computed, resized),
            ("c", Normal, 23.),
            ("d", computed, resized),
        ] {
            let actual = style(&html, id);
            assert_eq!(actual.computed_line_height(), value, "{css} {id}");
            assert_eq!(actual.line_height, px, "{css} {id}");
        }
    }
}

#[test]
fn zero_and_saturation_keep_the_original_factor() {
    for (size, used) in [("0", 0.), ("1e308px", f64::MAX)] {
        let html = format!(
            "<div id=p style='line-height:calc(2 * sign(1px));font-size:{size}'>
             <b id=x style='font-size:13px'></b>"
        );
        let parent = style(&html, "p");
        assert_eq!(parent.computed_line_height(), Factor(2.));
        assert_eq!(parent.line_height, used);
        let child = style(&html, "x");
        assert_eq!(child.computed_line_height(), Factor(2.));
        assert_eq!(child.line_height, 26.);
    }
    for (css, expected) in [
        ("0", Factor(0.)),
        ("calc(-1)", Factor(0.)),
        ("0%", Px(0.)),
        ("calc(-1px)", Px(0.)),
    ] {
        let x = style(&format!("<div id=x style='line-height:{css}'>"), "x");
        assert_eq!(x.computed_line_height(), expected, "{css}");
        assert_eq!(x.line_height, 0.);
    }
}

#[test]
fn only_the_winning_line_height_changes_the_computed_type() {
    let html = "<style>div{line-height:1.2}#a{line-height:normal!important}
        #b{line-height:calc(1.2)!important}</style>
        <body style='font-size:40px;line-height:48px'>
        <div id=a style='line-height:48px'></div>
        <div id=b style='line-height:normal'></div>
        <div id=c style='line-height:normal;line-height:calc(1cqw)!important'></div>
        <div id=d style='line-height:inherit;line-height:normal 1.2!important'></div>
        <div id=e style='line-height:normal;line-height:120%'></div>";
    for (id, expected) in [
        ("a", Normal),
        ("b", Factor(1.2)),
        ("c", Normal),
        ("d", Px(48.)),
        ("e", Px(48.)),
    ] {
        let actual = style(html, id);
        assert_eq!(actual.computed_line_height(), expected, "{id}");
        let used = if expected == Normal { 47. } else { 48. };
        assert_eq!(actual.line_height, used);
    }
}

#[test]
fn style_restrictions_select_the_typed_value_even_when_pixels_match() {
    use super::{InlinePolicy, compute_with_policy, elements};

    let html = "<link rel=stylesheet href=theme><style>div{line-height:calc(1.2)}</style>
        <div style='line-height:normal'><span></span></div>";
    let doc = crate::html::parse([html.as_bytes()], None).unwrap();
    let child = *elements(&doc).last().unwrap();
    // A linked rule supplies the length even when both inline sources
    // are blocked. The child inherits the winning type in every pass.
    let sheet = |href: &str| (href == "theme").then_some("div{font-size:40px;line-height:120%}");
    for (block_elements, block_attributes, expected) in [
        (false, false, Normal),
        (true, false, Normal),
        (false, true, Factor(1.2)),
        (true, true, Px(48.)),
    ] {
        let policy = InlinePolicy {
            block_elements,
            block_attributes,
            ..Default::default()
        };
        let map = compute_with_policy(&doc, &sheet, policy);
        assert_eq!(map[&child].computed_line_height(), expected);
        let used = if expected == Normal { 47. } else { 48. };
        assert_eq!(map[&child].line_height, used);
    }
}
