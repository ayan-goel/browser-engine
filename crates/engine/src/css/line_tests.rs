use super::{declaration::declarations, tests::style};

fn height(width: &str, args: &str) -> f64 {
    let html = format!(
        "<div style='container-type:inline-size;width:{width};padding:10px;border:2px solid'>
        <div id=x style='font-size:20px;line-height:17px;line-height:calc({args});color:red'>"
    );
    let x = style(&html, "x");
    assert_eq!(x.color, 0xff0000ff);
    x.line_height
}

#[test]
fn sign_uses_resolved_content_width_and_font_before_range_clamping() {
    for (width, px) in [("0px", 6.), ("199px", 6.), ("200px", 10.), ("201px", 14.)] {
        assert_eq!(height(width, "50% + 4px * SiGn(5CQW - 50%)"), px);
    }
    for (args, px) in [
        ("10cqw + 1em - 5%", 39.),
        ("1e308cqw", f64::MAX),
        ("1e308 * sign(2px) * 2 * 0", 0.),
        ("3 - sign(1em - 3ex) * 2", 100.),
        ("(3 - sign(0))*2", 120.),
        ("sign(-2)*-3px + 1px", 4.),
        ("sign(1 - 2) * 3", 0.),
        ("2 * sign(-0px)", 0.),
        ("(2 + 1) * (1px + 5%)", 6.),
        ("-1 * (-2em + 50%)", 30.),
        ("sign(2cqw - 8px) + sign(2cqw - 1px)", 0.),
    ] {
        assert_eq!(height("200px", args), px, "{args}");
    }
}

#[test]
fn numbers_inherit_as_factors_but_lengths_and_percentages_freeze() {
    for (args, expected) in [
        ("2 + sign(1cqw - 3px)", 12.),
        ("200% + sign(1cqw - 3px) * 100%", 20.),
        ("40px + sign(1cqw - 3px) * 20px", 20.),
    ] {
        let html = format!(
            "<div style='container-type:inline-size;width:200px'>
            <section style='container-type:inline-size;width:600px;line-height:calc({args});font-size:20px'>
            <span id=x style='font-size:12px;line-height:inherit'></span></section></div>"
        );
        assert_eq!(style(&html, "x").line_height, expected, "{args}");
    }
}

#[test]
fn nearest_container_uses_cascade_and_cannot_leak_into_siblings() {
    let html = "<style>main {container-type:INLINE-SIZE!important}
        span {line-height:17px;line-height:calc(10cqw)!important}</style>
        <main style='width:200px;container-type:normal'>
        <div style='container-type:inherit;width:25%'><span id=a></span></div>
        <div style='container-type:normal;width:10px'><span id=b></span></div>
        <div style='container-type:inline-size'><span id=c></span></div>
        <span id=d></span></main><span id=e></span>";
    for (id, px) in [("a", 5.), ("b", 20.), ("c", 17.), ("d", 20.), ("e", 17.)] {
        assert_eq!(style(html, id).line_height, px, "{id}");
    }
    assert_eq!(height("50%", "10cqw"), 17.);
    assert_eq!(height("auto", "10px * sign(1em - 2px)"), 10.);
}

#[test]
fn invalid_line_math_rejects_the_entire_declaration() {
    for args in [
        "1 + 1%",
        "0 + 1cqw",
        "2px * 0%",
        "sign(1px * 1px)",
        "sign(2 + 3em)",
        "sign()",
        "sign(1,2)",
        "sign (2)",
        "sign(2cqh)",
        "sign(2cqw- 2px)",
        "sign(1) -2",
        "(1)+ 2",
        "(5px) 2",
        "()",
        "2 ** 3",
        "* 2",
        "2 *",
        "1e999cqw",
        "1e308px * 2",
        "calc(2px)",
        "sign(2px) + 10px",
    ] {
        let css = format!("line-height:calc({args})!important");
        assert!(declarations(&css).is_empty(), "{args}");
        assert_eq!(height("100px", args), 17., "{args}");
    }
}

#[test]
fn limits_cover_the_whole_expression_including_groups_and_sign_arguments() {
    for count in [31, 32, 33] {
        let args = format!(
            "sign(1cqw + 1px) * ({})",
            vec!["1px"; count - 2].join(" + ")
        );
        assert_eq!(
            height("100px", &args),
            if count <= 32 { (count - 2) as f64 } else { 17. }
        );
    }
    for bytes in [1023, 1024, 1025] {
        let mut args = "sign(1cqw)*8px".to_owned();
        args.push_str(&" ".repeat(bytes - args.len()));
        assert_eq!(height("100px", &args), if bytes <= 1024 { 8. } else { 17. });
    }
    for depth in [31, 32, 33, 2000] {
        let args = format!("{}1cqw{}", "sign(".repeat(depth), ")".repeat(depth));
        assert_eq!(height("100px", &args), if depth <= 32 { 20. } else { 17. });
    }
}

#[test]
fn a_unit_conversion_must_not_turn_exact_cancellation_into_a_sign() {
    // Dividing seven by 100 before multiplying by 100 leaves a positive
    // rounding residual that sign() would amplify to an entire line.
    assert_eq!(height("100px", "1 + sign(7cqw - 7px)"), 20.);
    let page = "<div id=x style='font-size:100px;line-height:calc(1 + sign(7% - 7px))'>";
    assert_eq!(style(page, "x").line_height, 100.);
    assert_eq!(height("100px", "1 + sign(7cqw - 6.99999999999999px)"), 40.);
}

#[test]
fn container_queries_use_the_winning_display_alias() {
    for (prior, alias, expected) in [
        ("inline", "flow", 5.),
        ("inline", "flow block", 5.),
        ("inline", "block flow", 5.),
        ("block", "inline flow", 17.),
        ("block", "flow inline", 17.),
    ] {
        // An inline has no independent content width. A rejected alias
        // would keep the opposite prior mode and use the wrong basis.
        let html = format!(
            "<div style='display:{prior};display:{alias};container-type:inline-size;width:100px'>
            <span id=x style='line-height:17px;line-height:calc(10px + sign(2cqw - 10px) * 5px)'></span></div>"
        );
        assert_eq!(style(&html, "x").line_height, expected, "{alias}");
    }
}

#[test]
fn equal_used_heights_do_not_erase_the_computed_value() {
    let at = |height: &str, size: u8| {
        style(
            &format!("<div id=x style='font-size:{size}px;line-height:{height}'>"),
            "x",
        )
    };
    let normal = at("normal", 40);
    let factor = at("1.2", 40);
    let length = at("48px", 40);
    assert_eq!(
        [normal.line_height, factor.line_height, length.line_height],
        // The font asks for 36 px above the baseline, 9 below and a gap of 2.
        [47., 48., 48.]
    );
    assert_ne!(normal, factor);
    assert_ne!(factor, length);
    assert_ne!(length, normal);
    // Both products are zero. The original factor still has to survive.
    assert_ne!(at("1.2", 0), at("2", 0));
}
