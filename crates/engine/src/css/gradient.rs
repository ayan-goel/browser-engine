//! Gradients of every shape. A plain fade between two sides stays a small
//! value of its own, because most of them are and painting one is cheap.
mod ramp;
use super::{
    color::Color,
    object::{Offset, Position},
    token::{
        Token::{self, *},
        escaped, tokenize, trim,
    },
    units::Measure,
    variables,
};
mod shade;
pub(crate) use shade::Shade;

const MAX_STOPS: usize = 256;

/// Straight RGBA8 endpoints in increasing screen coordinate order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Linear {
    pub start: u32,
    pub end: u32,
    pub horizontal: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Extent {
    ClosestSide,
    ClosestCorner,
    FarthestSide,
    FarthestCorner,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape<L> {
    /// Degrees clockwise from a line that points up.
    Angle(f64),
    /// Toward a corner: right, bottom.
    Corner(bool, bool),
    Radial {
        circle: bool,
        extent: Extent,
        size: Option<[L; 2]>,
    },
    /// Around the center from this angle.
    Conic(f64),
}

/// A gradient as written, before its lengths and colors are known.
#[derive(Clone)]
pub(super) struct Source {
    shape: Shape<Measure>,
    center: Position,
    repeats: bool,
    stops: Vec<(Color, Option<Measure>)>,
}

/// A gradient without a size. Positions are lengths along its line.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ramp {
    shape: Shape<Offset>,
    center: [Offset; 2],
    repeats: bool,
    stops: Vec<(u32, Option<Offset>)>,
}

/// The arguments of a function, whether or not it held variables.
pub(super) fn arguments<'a>(token: &Token<'a>) -> Option<(&'a str, Vec<Token<'a>>)> {
    match token {
        // Bound the additional tokenizer independently of the document.
        // Expanded values already passed the custom component limits.
        Function(name, body) if body.len() <= super::calc::MAX_BYTES => {
            Some((name, tokenize(body)))
        }
        Expanded(name, args) => Some((name, variables::tokens(args)?)),
        _ => None,
    }
}

fn degrees(token: &Token<'_>) -> Option<f64> {
    let Number(n, unit) = token else { return None };
    Some(match unit.to_ascii_lowercase().as_str() {
        "deg" => *n,
        "turn" => n * 360.,
        "rad" => n.to_degrees(),
        "grad" => n * 0.9,
        "" if *n == 0. => 0.,
        _ => return None,
    })
}

fn word<'a>(token: &Token<'a>) -> Option<&'a str> {
    match token {
        Name(s) => Some(s),
        _ => None,
    }
}

impl Source {
    pub fn parse(token: &Token<'_>) -> Option<Self> {
        let (name, args) = arguments(token)?;
        let kinds = [
            ("linear-gradient", 0, false),
            ("repeating-linear-gradient", 0, true),
            ("radial-gradient", 1, false),
            ("repeating-radial-gradient", 1, true),
            ("conic-gradient", 2, false),
            ("repeating-conic-gradient", 2, true),
        ];
        let &(_, kind, repeats) = kinds.iter().find(|(key, ..)| escaped::matches(name, key))?;
        let mut parts: Vec<_> = args.split(|t| *t == Delim(',')).map(trim).collect();
        let mut source = Self {
            shape: match kind {
                0 => Shape::Angle(180.),
                1 => Shape::Radial {
                    circle: false,
                    extent: Extent::FarthestCorner,
                    size: None,
                },
                _ => Shape::Conic(0.),
            },
            center: Position::CENTER,
            repeats,
            stops: Vec::new(),
        };
        let head: Vec<_> = parts.first()?.iter().filter(|t| **t != Space).collect();
        // The first part may describe the line instead of a color.
        if head.is_empty() || source.line(kind, &head).is_some() {
            parts.remove(0);
        }
        for (at, part) in parts.iter().enumerate() {
            let before = source.stops.len();
            source.stop(part, kind == 2)?;
            // A bend needs a color on both sides.
            if source.stops.len() == before && (at == 0 || at + 1 == parts.len()) {
                return None;
            }
        }
        (2..=MAX_STOPS)
            .contains(&source.stops.len())
            .then_some(source)
    }

    fn line(&mut self, kind: u8, tokens: &[&Token<'_>]) -> Option<()> {
        let is =
            |token: &Token<'_>, key: &str| word(token).is_some_and(|w| w.eq_ignore_ascii_case(key));
        // Colors mix in the encoded space whatever the page asks for. The
        // difference is a shade, and dropping the fade would be worse.
        let end = tokens.iter().position(|t| is(t, "in"));
        let mixed = end.is_some();
        let tokens = &tokens[..end.unwrap_or(tokens.len())];
        if kind == 0 {
            match tokens {
                [] if mixed => {}
                [to, sides @ ..] if is(to, "to") => {
                    let mut across = None;
                    let mut along = None;
                    for side in sides {
                        let slot = match word(side)?.to_ascii_lowercase().as_str() {
                            "left" => across.replace(false),
                            "right" => across.replace(true),
                            "top" => along.replace(false),
                            "bottom" => along.replace(true),
                            _ => return None,
                        };
                        if slot.is_some() {
                            return None;
                        }
                    }
                    self.shape = match (across, along) {
                        (Some(right), Some(bottom)) => Shape::Corner(right, bottom),
                        (Some(right), None) => Shape::Angle(if right { 90. } else { 270. }),
                        (None, Some(bottom)) => Shape::Angle(if bottom { 180. } else { 0. }),
                        _ => return None,
                    };
                }
                [angle] => self.shape = Shape::Angle(degrees(angle)?),
                _ => return None,
            }
            return Some(());
        }
        let at = tokens.iter().position(|t| is(t, "at"));
        if let Some(at) = at {
            let mut place = Vec::new();
            for token in &tokens[at + 1..] {
                if !place.is_empty() {
                    place.push(Space);
                }
                place.push(**token);
            }
            self.center = Position::parse(&place)?;
        }
        let tokens = &tokens[..at.unwrap_or(tokens.len())];
        if kind == 2 {
            self.shape = match tokens {
                [] if mixed || at.is_some() => Shape::Conic(0.),
                [from, angle] if is(from, "from") => Shape::Conic(degrees(angle)?),
                _ => return None,
            };
            return Some(());
        }
        if tokens.is_empty() && at.is_none() && !mixed {
            return None;
        }
        let mut round = None;
        let mut reach = Extent::FarthestCorner;
        let mut sizes = Vec::new();
        for token in tokens {
            match word(token).map(str::to_ascii_lowercase).as_deref() {
                Some("circle") => round = Some(true),
                Some("ellipse") => round = Some(false),
                Some("closest-side") => reach = Extent::ClosestSide,
                Some("closest-corner") => reach = Extent::ClosestCorner,
                Some("farthest-side") => reach = Extent::FarthestSide,
                Some("farthest-corner") => reach = Extent::FarthestCorner,
                _ => sizes.push(Measure::nonnegative(&[**token])?),
            }
        }
        let size = match sizes[..] {
            [] => None,
            [r] => Some([r, r]),
            [x, y] => Some([x, y]),
            _ => return None,
        };
        self.shape = Shape::Radial {
            circle: round.unwrap_or(sizes.len() == 1),
            extent: reach,
            size,
        };
        Some(())
    }

    fn stop(&mut self, tokens: &[Token<'_>], around: bool) -> Option<()> {
        let mut parts = tokens.iter().filter(|t| **t != Space).peekable();
        let place = |token: &Token<'_>| match around.then(|| degrees(token)).flatten() {
            Some(angle) => Some(Measure::Percent(angle / 3.6)),
            None => Measure::parse(*token),
        };
        // A place alone only bends the fade between its neighbors.
        if place(parts.peek()?).is_some() {
            return (parts.count() == 1).then_some(());
        }
        let color = Color::parse(&[*parts.next()?])?;
        let mut any = false;
        for token in parts {
            self.stops.push((color.clone(), Some(place(token)?)));
            any = true;
        }
        if !any {
            self.stops.push((color, None));
        }
        Some(())
    }

    pub fn resolve(&self, current: u32, em: f64, rem: f64) -> Ramp {
        let length = |m: Measure| Offset::new(m, em, rem);
        Ramp {
            shape: match self.shape {
                Shape::Angle(a) => Shape::Angle(a),
                Shape::Corner(x, y) => Shape::Corner(x, y),
                Shape::Conic(a) => Shape::Conic(a),
                Shape::Radial {
                    circle,
                    extent,
                    size,
                } => Shape::Radial {
                    circle,
                    extent,
                    size: size.map(|s| s.map(length)),
                },
            },
            center: self.center.compute(em, rem),
            repeats: self.repeats,
            stops: self
                .stops
                .iter()
                .map(|(c, at)| (c.clone().resolve(current, em, rem), at.map(length)))
                .collect(),
        }
    }
}
