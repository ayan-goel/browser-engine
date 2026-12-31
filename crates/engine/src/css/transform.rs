use super::{
    declaration::{Choice, Specified},
    token::{
        Token::{self, *},
        escaped, tokenize, trim,
    },
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Axis {
    pub scale: f64,
    px: f64,
    fraction: f64,
}

impl Axis {
    const IDENTITY: Self = Self {
        scale: 1.,
        px: 0.,
        fraction: 0.,
    };

    pub(crate) fn offset(self, extent: f64) -> f64 {
        self.px + (self.fraction + (1. - self.scale) * 0.5) * extent
    }

    /// The move alone, for a box of this extent.
    pub(crate) fn shift(self, extent: f64) -> f64 {
        self.px + self.fraction * extent
    }

    fn append(&mut self, scale: bool, argument: Token<'_>) -> Option<()> {
        let Number(value, unit) = argument else {
            return None;
        };
        if scale {
            self.scale *= value;
            // Limit intermediate magnification too. A later inverse cannot
            // undo overflow or recover a translation lost to underflow.
            return (unit.is_empty() && (0.0625..=16.).contains(&self.scale)).then_some(());
        }
        // CSS post-multiplies each function. Only preceding scales act
        // on this shift, whose percentage basis is still unknown here.
        if unit == "%" {
            self.fraction += self.scale * (value / 100.);
        } else if unit.eq_ignore_ascii_case("px") || (unit.is_empty() && value == 0.) {
            self.px += self.scale * value;
        } else {
            return None;
        }
        (self.px.is_finite() && self.fraction.is_finite()).then_some(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Transform {
    pub x: Axis,
    pub y: Axis,
}

impl Transform {
    pub(crate) fn scales(&self) -> bool {
        self.x.scale != 1. || self.y.scale != 1.
    }

    /// The same without its moves.
    pub(crate) fn still(self) -> Self {
        let still = |axis: Axis| Axis {
            scale: axis.scale,
            ..Axis::IDENTITY
        };
        Self {
            x: still(self.x),
            y: still(self.y),
        }
    }

    fn function(&mut self, name: &str, args: &[Token<'_>]) -> Option<()> {
        let mut parts = args.split(|t| *t == Delim(','));
        let [a] = trim(parts.next()?) else {
            return None;
        };
        let b = match parts.next().map(trim) {
            None => None,
            Some([b]) if parts.next().is_none() => Some(*b),
            _ => return None,
        };
        match name {
            "translate" | "scale" => {
                self.x.append(name == "scale", *a)?;
                if name == "scale" || b.is_some() {
                    self.y.append(name == "scale", b.unwrap_or(*a))?;
                }
                Some(())
            }
            "translatex" | "scalex" if b.is_none() => self.x.append(name == "scalex", *a),
            "translatey" | "scaley" if b.is_none() => self.y.append(name == "scaley", *a),
            _ => None,
        }
    }

    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        if let [Name(word) | EscapedName(word)] = tokens {
            return if escaped::matches(word, "inherit") {
                Some(Choice::Inherit)
            } else {
                ["none", "initial", "unset", "revert", "revert-layer"]
                    .iter()
                    .any(|v| escaped::matches(word, v))
                    .then_some(Choice::Initial)
            };
        }
        let mut result = Self {
            x: Axis::IDENTITY,
            y: Axis::IDENTITY,
        };
        let mut count = 0;
        for &token in tokens {
            if token == Space {
                continue;
            }
            let Function(name, body) = token else {
                return None;
            };
            count += 1;
            // Bound both the number and size of secondary tokenizations.
            // No prefix reaches the cascade when any component fails.
            if count > 16 || body.len() > 256 {
                return None;
            }
            let name = [
                "translate",
                "translatex",
                "translatey",
                "scale",
                "scalex",
                "scaley",
            ]
            .into_iter()
            .find(|word| escaped::matches(name, word))?;
            result.function(name, &tokenize(body))?;
        }
        (count > 0).then_some(Choice::Value(result))
    }
}

impl Choice<Transform> {
    pub(super) fn apply(self, style: &mut Specified) {
        if style.visual.is_some() || !matches!(self, Self::Initial) {
            style.visual.get_or_insert_with(Default::default).transform = self;
        }
    }
}

impl super::Computed {
    pub(crate) fn block_transform(&self) -> Option<&Transform> {
        let transform = self.effects()?.transform.as_ref()?;
        (self.display.is_block() && !self.positioned()).then_some(transform)
    }

    /// The transform of a box that is placed on its own, after the layout of
    /// everything around it.
    pub(crate) fn placed_transform(&self) -> Option<&Transform> {
        self.effects()?.transform.as_ref()
    }
}
