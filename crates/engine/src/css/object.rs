//! Image fitting and the horizontal and vertical parts of a CSS position.
use super::{
    Computed,
    declaration::Choice,
    token::{Token, escaped},
    units::Measure,
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Fit {
    #[default]
    Fill,
    Cover,
    Contain,
    None,
    ScaleDown,
}

impl Fit {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        let [Token::Name(name) | Token::EscapedName(name)] = tokens else {
            return None;
        };
        [
            ("fill", Self::Fill),
            ("cover", Self::Cover),
            ("contain", Self::Contain),
            ("none", Self::None),
            ("scale-down", Self::ScaleDown),
        ]
        .into_iter()
        .find_map(|(key, fit)| escaped::matches(name, key).then_some(fit))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Position(pub [Axis; 2]);

#[derive(Clone, Copy)]
pub(super) struct Axis {
    amount: Measure,
    far: bool,
}

const CENTER: Axis = Axis {
    amount: Measure::Percent(50.),
    far: false,
};

fn edge(token: Token<'_>, horizontal: bool) -> Option<bool> {
    let (Token::Name(word) | Token::EscapedName(word)) = token else {
        return None;
    };
    let (near, far) = if horizontal {
        ("left", "right")
    } else {
        ("top", "bottom")
    };
    if escaped::matches(word, near) {
        Some(false)
    } else {
        escaped::matches(word, far).then_some(true)
    }
}

pub(super) fn component(token: Token<'_>, horizontal: bool) -> Option<Axis> {
    match token {
        Token::Name(word) | Token::EscapedName(word) if escaped::matches(word, "center") => {
            Some(CENTER)
        }
        Token::Number(..) => Some(Axis {
            amount: Measure::parse(token)?,
            far: false,
        }),
        _ => Some(Axis {
            amount: Measure::Px(0.),
            far: edge(token, horizontal)?,
        }),
    }
}

impl Position {
    pub(super) const CENTER: Self = Self([CENTER; 2]);
    pub(super) const START: Self = Self(
        [Axis {
            amount: Measure::Px(0.),
            far: false,
        }; 2],
    );

    pub(super) fn compute(self, em: f64, rem: f64) -> [Offset; 2] {
        self.0.map(|axis| axis.compute(em, rem))
    }

    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        use Token::Space;
        let pair = match *tokens {
            [one] => match component(one, true) {
                Some(x) => [x, CENTER],
                None => [CENTER, component(one, false)?],
            },
            // Only keywords can swap axes. In particular, "right 10px"
            // places the top at 10px and is not an inset from the right.
            [a, Space, b] => match (component(a, true), component(b, false)) {
                (Some(x), Some(y)) => [x, y],
                _ if !matches!(a, Token::Number(..)) && !matches!(b, Token::Number(..)) => {
                    [component(b, true)?, component(a, false)?]
                }
                _ => return None,
            },
            [a, Space, da, Space, b, Space, db] => {
                let h = edge(a, true).is_some();
                let first = Axis {
                    amount: Measure::parse(da)?,
                    far: edge(a, h)?,
                };
                let second = Axis {
                    amount: Measure::parse(db)?,
                    far: edge(b, !h)?,
                };
                if h { [first, second] } else { [second, first] }
            }
            _ => return None,
        };
        Some(Self(pair))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Offset {
    fraction: f64,
    px: f64,
}

impl Offset {
    pub(crate) fn resolve(self, spare: f64) -> f64 {
        self.fraction * spare + self.px
    }

    /// The same along a length in device pixels.
    pub(crate) fn scaled(self, whole: f64, zoom: f64) -> f64 {
        self.fraction * whole + self.px * zoom
    }

    pub(super) fn new(amount: Measure, em: f64, rem: f64) -> Self {
        Axis { amount, far: false }.compute(em, rem)
    }
}

impl Axis {
    /// This far in from the side the keyword names.
    pub(super) fn inset(self, amount: Measure) -> Self {
        Self { amount, ..self }
    }

    fn compute(self, em: f64, rem: f64) -> Offset {
        // Bound extreme offsets before they multiply a scaled image.
        // Values beyond the layout range stay outside ordinary viewports.
        const LIMIT: f64 = 16_777_216.;
        let (fraction, px) = match self.amount {
            Measure::Percent(p) => (p.clamp(-LIMIT, LIMIT) / 100., 0.),
            length => (0., length.pixels(em, rem).clamp(-LIMIT, LIMIT)),
        };
        if self.far {
            Offset {
                fraction: 1. - fraction,
                px: -px,
            }
        } else {
            Offset { fraction, px }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Object {
    pub fit: Fit,
    pub position: [Offset; 2],
}

#[derive(Default)]
pub(super) struct Draft {
    pub fit: Choice<Fit>,
    pub position: Choice<Position>,
}

impl Draft {
    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Option<Box<Object>> {
        let initial = Object {
            fit: Fit::Fill,
            position: [Offset {
                fraction: 0.5,
                px: 0.,
            }; 2],
        };
        let outer = parent.object().unwrap_or(&initial);
        let value = Object {
            fit: self.fit.resolve(initial.fit, outer.fit, |v| v),
            position: self
                .position
                .resolve(initial.position, outer.position, |p| {
                    p.0.map(|axis| axis.compute(output.font.size, rem))
                }),
        };
        (value != initial).then(|| Box::new(value))
    }
}
