//! Transforms with parts that nothing here can draw.
use super::*;

/// Keep the moves and scales of a transform and drop its turns. A turned
/// box is close to its place, and an untransformed one is often far away.
pub(super) fn movement<'a>(values: &[Token<'a>]) -> Option<(String, Values<'a>)> {
    let mut out: Values<'a> = Vec::new();
    let mut gone = false;
    let mut changed = false;
    for token in values {
        let (name, args) = match token {
            Space => continue,
            Function(name, body) => (*name, Some(crate::css::token::tokenize(body))),
            Expanded(name, parts) => (*name, crate::css::variables::tokens(parts)),
            _ => return None,
        };
        let args = args?;
        let numbers: Vec<_> = args
            .iter()
            .filter(|t| !matches!(t, Space | Delim(',')))
            .collect();
        let small = |t: &&Token<'_>| matches!(t, Number(n, _) if n.abs() < 0.0625);
        let first = numbers.first().copied();
        match name.to_ascii_lowercase().as_str() {
            "scale" | "scalex" | "scaley" if first.is_some_and(|t| small(&t)) => gone = true,
            "translate" | "translatex" | "translatey" | "scale" | "scalex" | "scaley" => {
                out.push(*token);
            }
            "translate3d" => {
                // The third axis only moves toward the viewer.
                let Function(_, body) = token else {
                    return None;
                };
                let end = body.rfind(',')?;
                out.push(Function("translate", &body[..end]));
                changed = true;
            }
            "scale3d" => {
                let Function(_, body) = token else {
                    return None;
                };
                let end = body.rfind(',')?;
                out.push(Function("scale", &body[..end]));
                changed = true;
            }
            "rotate" | "rotatex" | "rotatey" | "rotatez" | "rotate3d" | "skew" | "skewx"
            | "skewy" | "translatez" | "scalez" | "perspective" | "matrix" | "matrix3d" => {
                changed = true;
            }
            _ => return None,
        }
    }
    if gone {
        return Some(("visibility".into(), vec![Name("hidden")]));
    }
    if out.is_empty() {
        out.push(Name("none"));
    }
    changed.then(|| ("transform".into(), out))
}
