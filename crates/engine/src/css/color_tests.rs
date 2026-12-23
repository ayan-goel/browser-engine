#[path = "../../tests/wpt/corpus.rs"]
mod corpus;

use super::{Length, declaration::declarations, tests::style};

#[test]
fn pinned_color_declarations_before_cascade() {
    let mut counts = (0, 0, 0);
    for case in corpus::cases() {
        let expected = if case.expected.is_none() {
            counts.1 += 1;
            0
        } else if case.known_gap() {
            counts.2 += 1;
            0
        } else {
            counts.0 += 1;
            1
        };
        let css = format!("color:{}", case.input);
        assert_eq!(
            declarations(&css).len(),
            expected,
            "{}:{} {css}",
            case.file,
            case.line
        );
    }
    assert_eq!(counts, (100, 40, 2));
}

#[test]
fn literals_mix_units_and_round_each_clamped_channel_once() {
    for (value, expected) in [
        ("rgb(1 2 3 / calc(.5))", 0x01020380),
        ("rgb(2.5, 3.4, 4.6)", 0x030305ff),
        ("rgb(2.5 3.4 4.6)", 0x030305ff),
        ("RGBA( 10% 50% 90% / 30% )", 0x1a80e64d),
        ("rgba(-1 256 1e1/.5)", 0x00ff0a80),
        ("rgb(1e308% 2 -3%/2)", 0xff0200ff),
        ("rgb(20% 51 40% / -1%)", 0x33336600),
        ("rgb(1 2 3/0.49999)", 0x0102037f),
        ("rgb(0.49 0.5 0.51/120%)", 0x000101ff),
        (r"r\gb(0 20% 102)", 0x003366ff),
        (r"r\67 bA(0 20% 102/0.3)", 0x0033664d),
        ("rgb(/*a*/+1\t/**/ 2\n3 /**/ / /**/50%)", 0x01020380),
    ] {
        let page = format!("<p id=x style='color:#123456;color:{value};width:73px'>");
        let x = style(&page, "x");
        assert_eq!(x.color, expected, "{value}");
        assert_eq!(x.width(), Length::Px(73.), "{value}");
    }
}

fn rejected(value: &str) {
    let css = format!("color:{value} !important");
    assert!(declarations(&css).is_empty(), "{css}");
    let page = format!("<p id=x style='color:#123456;{css};width:73px'>");
    let x = style(&page, "x");
    assert_eq!(x.color, 0x123456ff, "{value}");
    assert_eq!(x.width(), Length::Px(73.), "{value}");
}

#[test]
fn unsupported_or_malformed_components_never_win_the_cascade() {
    for value in [
        "rgb(1 2)",
        "rgb(1 2 3 4)",
        "rgb(1 2 3 /)",
        "rgb(/ 1 2 3)",
        "rgb(1 2/3)",
        "rgb(1 2 3//4)",
        "rgb(1 2 3/4 /5)",
        "rgb(1 2 3/4 5)",
        "rgba(1 2 3, .5)",
        "rgba(1, 2, 3 / .5)",
        "rgba(1, 2 3/.5)",
        "rgba(1 2, 3, .5)",
        "rgb(1, 2%, 3)",
        "rgb(1 2 3px)",
        "rgb(1 2 3 / 1deg)",
        "rgb(1 2 3 / none)",
        "rgb(1 none 3)",
        "rgb(1 2 3 / calc(.5 + 0%))",
        "rgb(from red r g b)",
        "rgb(1e999 2 3)",
        "rgb(1 2 3/1e999%)",
        "rgb(1\u{b}2 3)",
        "rgb(1 2 3) red",
        "rgb/**/(1 2 3)",
        r"r\67  b(1 2 3)",
        r"rgb(1 2 3 \/ .5)",
    ] {
        rejected(value);
    }
}

#[test]
fn rgb_argument_budget_includes_raw_comment_bytes() {
    for channels in ["1 2 3", "1,2,3", "calc(1),2,3", "1 2 3/calc(1)"] {
        for bytes in [1023, 1024, 1025] {
            let padding = "x".repeat(bytes - channels.len() - 4);
            let value = format!("rgb({channels}/*{padding}*/)");
            if bytes <= 1024 {
                let page = format!("<p id=x style='color:{value}'>");
                assert_eq!(style(&page, "x").color, 0x010203ff);
            } else {
                rejected(&value);
            }
        }
    }
}

#[test]
fn currentcolor_uses_the_winning_value_including_inherited_alpha() {
    let page = r"<style>div {color:rgba(10 20% 30 / 50%) !important}</style>
        <div style='color:red'><p id=x style='color:currentcolor;
        background:currentcolor;border:1px solid currentcolor'></p></div>";
    let x = style(page, "x");
    assert_eq!(x.color, 0x0a331e80);
    assert_eq!(x.background, x.color);
    assert_eq!(x.border_color, x.color);
}

#[test]
#[cfg(target_pointer_width = "64")]
fn calculated_colors_fit_the_existing_declaration_budget() {
    // Sheets hold one Declaration per property. Keep the pre-math size
    // ceiling so ordinary declarations pay no additional storage cost.
    assert!(size_of::<super::declaration::Declaration>() <= 176);
    println!(
        "Color {} Declaration {} Specified {} Computed {}",
        size_of::<super::color::Color>(),
        size_of::<super::declaration::Declaration>(),
        size_of::<super::declaration::Specified>(),
        size_of::<super::Computed>()
    );
}

#[path = "color_math_tests.rs"]
mod math;
