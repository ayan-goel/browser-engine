use super::{Edges, Length::*, tests::style};

#[test]
fn box_units_use_final_font_and_defer_percentages() {
    let page = "<html id=r style='width:3rem;font-size:125%'>
        <body id=b><div id=x style='width:75%;height:2em;margin:-1.5rem auto 0 1em;
        padding:5% .5em 0;font-size:50%'></div>";
    assert_eq!(style(page, "r").width(), Px(60.));
    let body = style(page, "b");
    assert_eq!(body.width(), Auto);
    assert_eq!(body.height(), Auto);
    assert_eq!(body.margin(), Edges::all(Px(8.)));
    let x = style(page, "x");
    assert_eq!(x.width(), Percent(75.));
    assert_eq!(x.height(), Px(20.));
    assert_eq!(
        x.margin(),
        Edges {
            top: Px(-30.),
            right: Auto,
            bottom: Px(0.),
            left: Px(10.)
        }
    );
    assert_eq!(
        x.padding(),
        Edges {
            top: Percent(5.),
            right: Px(5.),
            bottom: Px(0.),
            left: Px(5.)
        }
    );
}

#[test]
fn shorthand_and_longhands_compete_per_side() {
    let page = "<style>p { margin-left: 4px!important; margin:0 3px; padding: 1px 2px 3px 4px; }
        #x { margin: 2em; padding-left:0; }
        </style><p id=x style='margin-top:10%;padding-bottom:.25rem'>";
    let x = style(page, "x");
    assert_eq!(
        x.margin(),
        Edges {
            top: Percent(10.),
            right: Px(32.),
            bottom: Px(32.),
            left: Px(4.)
        }
    );
    assert_eq!(
        x.padding(),
        Edges {
            top: Px(1.),
            right: Px(2.),
            bottom: Px(4.),
            left: Px(0.)
        }
    );
}

#[test]
fn invalid_shorthands_are_atomic_and_auto_is_restricted() {
    let page = "<!doctype html><p id=x style='padding:3px; padding:1px -1px; padding-top:auto;
        margin:1%; margin:0 0 0 0 0; margin-left:0 1px; height:20px; height:-2%;
        width:100%;width:5; width:4vmin; width:NaNpx; padding:1px bad!important'>";
    let x = style(page, "x");
    assert_eq!(x.padding(), Edges::all(Px(3.)));
    assert_eq!(x.margin(), Edges::all(Percent(1.)));
    assert_eq!(x.height(), Px(20.));
    assert_eq!(x.width(), Percent(100.));
}

#[test]
fn explicit_inherit_copies_resolved_edges_and_unset_clears_ua() {
    let page = "<div style='font-size:24px;margin:1em; padding:2em; width:50%'>
        <p id=x style='font-size:12px; margin:inherit; padding-left:inherit; width:inherit'>
        <p id=y style='margin:unset'>";
    let x = style(page, "x");
    assert_eq!(x.margin(), Edges::all(Px(24.)));
    assert_eq!(x.padding().left, Px(48.));
    assert_eq!(x.padding().right, Px(0.));
    assert_eq!(x.width(), Percent(50.));
    assert_eq!(style(page, "y").margin(), Edges::all(Px(0.)));
}

#[test]
fn borders_resolve_width_style_and_color_independently() {
    let page = "<style>div{border:solid .5em #123;border-width:1px 2px 3px;
        border-left-width:.25em; border-top-style:none; border-width:2px 10%;
        border:dotted red; border-color:currentColor; color:blue}
        </style><div id=x><span id=y style='border:inherit'></span></div>";
    let x = style(page, "x");
    assert_eq!(
        x.border_width,
        Edges {
            top: 0.,
            right: 2.,
            bottom: 3.,
            left: 4.
        }
    );
    assert_eq!(x.border_color, 0x0000ffff);
    assert_eq!(style(page, "y").border_width, x.border_width);
}

#[test]
fn border_omissions_reset_defaults_and_width_alone_is_hidden() {
    let page = "<div id=x style='border: 4px solid red; border:solid; color:#456'>
        <span id=y style='border-width:10px'></span>
        <span id=z style='border:2px solid; border:none'></span></div>";
    assert_eq!(style(page, "x").border_color, 0x445566ff);
    assert_eq!(style(page, "x").border_width, Edges::all(3.));
    assert_eq!(style(page, "y").border_width, Edges::all(0.));
    assert_eq!(style(page, "z").border_width, Edges::all(0.));
}

#[test]
fn rgb_and_alpha_channels_clamp_and_reject_invalid_components() {
    let page = "<p id=x style='background-color:rgba(10, 20, 30, .5);color:rgb(100%,0%,50%);
        color:rgb(0,0);color:rgb(0,0%,0);border:rgb(256,-2,1) solid 1px'>";
    let x = style(page, "x");
    assert_eq!(x.background, 0x0a141e80);
    assert_eq!(x.color, 0xff0080ff);
    assert_eq!(x.border_color, 0xff0001ff);
}

#[test]
fn comment_between_function_name_and_parenthesis_does_not_make_a_function() {
    let x = style("<p id=x style='color:#456;color:rgb/**/(1,2,3)'>", "x");
    assert_eq!(x.color, 0x445566ff);
}

#[test]
fn siblings_reuse_parent_line_factor_and_border_style_after_a_deep_subtree() {
    let page = format!(
        "<main style='line-height:2;border:0 solid'> {} {}
         <div id=x style='font-size:10px;border-style:inherit;border-width:4px'>",
        "<div style='line-height:5px;border:none'>".repeat(240),
        "</div>".repeat(240)
    );
    let x = style(&page, "x");
    assert_eq!(x.line_height, 20.);
    assert_eq!(x.border_width, Edges::all(4.));
}

#[test]
fn explicit_reset_and_invalid_border_keep_earlier_valid_values() {
    let page = "<style>* {padding:8px; color:navy} div {border:1px solid red}
        </style><div id=x style='padding:initial; border:1px solid none;
        border:1px 2px solid blue; border-top-width:3px; border-left-style:none'>";
    let x = style(page, "x");
    assert_eq!(x.padding(), Edges::all(Px(0.)));
    assert_eq!(
        x.border_width,
        Edges {
            top: 3.,
            right: 1.,
            bottom: 1.,
            left: 0.
        }
    );
    assert_eq!(x.border_color, 0xff0000ff);
    assert_eq!(x.color, 0x000080ff);
}

#[path = "../../tests/wpt/box_cases.rs"]
mod box_cases;

#[test]
fn pinned_box_declarations_reject_invalid_inputs_before_cascade() {
    // A computed fallback alone cannot distinguish parser rejection from
    // accepting a declaration that happens to leave the same edges in place.
    let mut rejected = 0;
    let cases = box_cases::cases();
    assert_eq!(cases.len(), 72);
    for case in cases {
        let css = format!("{}:{}", case.property, case.input);
        let declarations = super::declaration::declarations(&css);
        let invalid = case.expected == box_cases::Expected::Invalid;
        assert_eq!(
            declarations.len(),
            usize::from(!invalid),
            "{}:{} {css}",
            case.file,
            case.line
        );
        rejected += usize::from(invalid);
    }
    assert_eq!(rejected, 17);
}
