//! Attributes from before CSS on `font`, `body` and `img`. Like the table
//! hints, they stay below every author rule.
use super::{hints::integer, *};

// Named sizes of the seven steps, at the 16 px default.
const STEPS: [f64; 7] = [10., 13., 16., 18., 24., 32., 48.];

#[inline(never)]
pub(super) fn apply(name: &str, attributes: &Attributes, style: &mut Specified) {
    let get = |key: &str| attributes.get(key).map(String::as_str);
    let ink = |key: &str| get(key).and_then(super::color::legacy).map(Color::Rgba);
    match name {
        "font" => {
            if let Some(color) = ink("color") {
                style.color = Value(color);
            }
            if let Some(step) = get("size").and_then(step) {
                style.text.set_named_size(STEPS[step]);
            }
        }
        "body" => {
            if let Some(color) = ink("text") {
                style.color = Value(color);
            }
            if let Some(color) = ink("bgcolor") {
                style.background = Value(color);
            }
            // Two browsers once had one name each. The first present wins.
            let gap = |names: [&str; 2]| names.into_iter().find_map(get).and_then(integer);
            style.dimensions.space(
                gap(["marginheight", "topmargin"]),
                gap(["marginwidth", "leftmargin"]),
            );
        }
        "img" => {
            let gap = |key| get(key).and_then(integer);
            style.dimensions.space(gap("vspace"), gap("hspace"));
            if let Some(width) = gap("border").filter(|width| *width > 0.) {
                style.border = Border::solid(width, Color::Current);
            }
        }
        _ => {}
    }
}

/// The `size` of a `font` element: 1 to 7, or steps from the usual 3.
fn step(text: &str) -> Option<usize> {
    let text = text.trim_start_matches([' ', '\t', '\n', '\x0c', '\r']);
    let size = match text.as_bytes().first()? {
        b'+' => 3. + integer(&text[1..])?,
        b'-' => 3. - integer(&text[1..])?,
        _ => integer(text)?,
    };
    Some(size.clamp(1., 7.) as usize - 1)
}
