use super::{declarations, rejected, style};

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
