use super::Token::{self, Number};

fn degrees(token: Token<'_>) -> Option<f64> {
    let Number(value, unit) = token else {
        return None;
    };
    // Reduce in the source unit first. Scaling a large finite turn count
    // to degrees before wrapping could overflow and lose the hue.
    let period = if unit.is_empty() || unit.eq_ignore_ascii_case("deg") {
        360.
    } else if unit.eq_ignore_ascii_case("grad") {
        400.
    } else if unit.eq_ignore_ascii_case("turn") {
        1.
    } else if unit.eq_ignore_ascii_case("rad") {
        std::f64::consts::TAU
    } else {
        return None;
    };
    Some(value.rem_euclid(period) * (360. / period))
}

fn percent(token: Token<'_>, legacy: bool) -> Option<f64> {
    match token {
        Number(n, "%") => Some(n.clamp(0., 100.)),
        Number(n, "") if !legacy => Some(n.clamp(0., 100.)),
        _ => None,
    }
}

pub(super) fn convert([h, s, l]: [Token<'_>; 3], alpha: u8, legacy: bool) -> Option<u32> {
    let hue = degrees(h)?;
    let light = percent(l, legacy)?;
    let saturation = percent(s, legacy)?;
    let range = light.min(100. - light);
    // Each primary stays at its maximum within 60 degrees of its center,
    // falls linearly to its minimum at 120 and stays there until the return.
    // Defer division by 100% and the 30° half-ramp to keep integer inputs
    // exact through interpolation, including half-byte ties.
    let scale = 100. * 30.;
    let channel = |center: f64| {
        let distance = (hue - center).abs();
        let arc = distance.min(360. - distance);
        let ramp = (90. - arc).clamp(-30., 30.);
        let level = light * scale + saturation * range * ramp;
        (level * 255. / (100. * scale)).round() as u8
    };
    Some(u32::from_be_bytes([
        channel(0.),
        channel(120.),
        channel(240.),
        alpha,
    ]))
}
