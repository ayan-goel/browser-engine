use super::{declarations, rejected, style};

#[test]
fn raw_argument_limit_includes_comments_before_substitution() {
    for args in ["120 100% 50%", "120,100%,50%", "var(--h,120) 100% 50%"] {
        for size in [1023, 1024, 1025] {
            let padding = "x".repeat(size - args.len() - 4);
            let value = format!("hsla({args}/*{padding}*/)");
            if size > 1024 {
                rejected(&value);
                continue;
            }
            let css = format!("color:{value}");
            assert_eq!(declarations(&css).len(), 1);
            assert_eq!(
                style(&format!("<p id=x style='{css}'>"), "x").color,
                0x00ff00ff
            );
        }
    }
}

#[test]
fn expanded_tokens_are_charged_before_hsl_conversion() {
    for size in [127, 128, 129] {
        // The wrapper, three channels and final separator use five slots.
        // Each comment leaves a distinct space without changing the hue.
        let spaces = " /**/".repeat(size - 5);
        let page = format!(
            "<body style='color:blue'><p id=x style='--pair:120{spaces}100%;\
             color:red;color:hsl(var(--pair) 50%)'>"
        );
        let expected = if size <= 128 { 0x00ff00ff } else { 0x0000ffff };
        assert_eq!(style(&page, "x").color, expected);
    }
}

#[test]
fn invalid_tokens_never_enter_the_cascade() {
    for value in [
        "hsla(0,100%,50%,)",
        "hsl(0 50%)",
        "hsl(0 50% 50% 20%)",
        "hsl(0 50% 50% / 1e999)",
        "hsl(0 50% 50% / none)",
        "hsl(0 20px 10%)",
        "hsl(0 20% 10em)",
        "hsl(0 50% 50%) red",
        "hsl(0 50% 50%/var(bad))",
        "hsl/**/(120 100% 50%)",
        r"hsl(120d\65 g 100% 50%)",
    ] {
        rejected(value);
        assert!(declarations(&format!("border:2px solid {value}")).is_empty());
    }
}

#[test]
fn interpolated_half_bytes_round_up_without_biasing_neighbors() {
    // At 110 degrees red is one sixth of the way from 12.5% to 37.5%,
    // exactly 42.5 bytes. A small increase in hue must drop it below half.
    for (hue, expected) in [
        ("109.999", 0x2b6020ff),
        ("110", 0x2b6020ff),
        ("110.001", 0x2a6020ff),
    ] {
        let page = format!("<p id=x style='color:hsl({hue} 50% 25%)'>");
        assert_eq!(style(&page, "x").color, expected, "{hue}");
    }
}
