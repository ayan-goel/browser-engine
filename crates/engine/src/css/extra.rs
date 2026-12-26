//! Rare box values. One pointer in the optional effects holds them all, so
//! other decorated elements never carry the individual fields.
use super::{
    Computed, Length,
    declaration::{Choice, Specified},
    decoration,
    generated::Generated,
    inline_shift, shadow,
    token::Token::{self, Name, Number},
    units::Measure,
};
use crate::layout::Shadow;

#[derive(Clone)]
pub(super) enum Property {
    Clear(Choice<bool>),
    Hidden(Choice<bool>),
    Opacity(Choice<f64>),
    Shadow(Choice<shadow::List>),
}

#[derive(Default)]
pub(super) struct Draft {
    clear: Choice<bool>,
    // Absent means undeclared, which inherits.
    hidden: Option<Choice<bool>>,
    opacity: Choice<f64>,
    shadow: Choice<shadow::List>,
    pub decoration: decoration::Draft,
    /// The length of a `vertical-align` without a keyword.
    pub raise: Choice<Measure>,
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        Some(match name {
            // One side needs its own float edge, which layout does not keep.
            "clear" => Self::Clear(Choice::parse(tokens, false, |v| match v {
                [Name(s)] if s.eq_ignore_ascii_case("both") => Some(true),
                [Name(s)] if s.eq_ignore_ascii_case("none") => Some(false),
                _ => None,
            })?),
            "opacity" => Self::Opacity(Choice::parse(tokens, false, |v| {
                let value = match v {
                    [Number(n, "")] => *n,
                    [Number(n, "%")] => n / 100.,
                    _ => return None,
                };
                Some(value.clamp(0., 1.))
            })?),
            "box-shadow" => Self::Shadow(shadow::parse(tokens)?),
            // Collapse removes table tracks, which this subset cannot do.
            "visibility" => Self::Hidden(Choice::parse(tokens, true, |v| match v {
                [Name(s)] if s.eq_ignore_ascii_case("hidden") => Some(true),
                [Name(s)] if s.eq_ignore_ascii_case("visible") => Some(false),
                _ => None,
            })?),
            _ => return None,
        })
    }

    pub fn apply(&self, style: &mut Specified) {
        let draft = style
            .visual
            .get_or_insert_with(Default::default)
            .extra
            .get_or_insert_with(Default::default);
        match self {
            Self::Clear(value) => draft.clear = *value,
            Self::Hidden(value) => draft.hidden = Some(*value),
            Self::Opacity(value) => draft.opacity = *value,
            Self::Shadow(value) => draft.shadow = value.clone(),
        }
    }
}

impl Draft {
    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Option<Box<Extra>> {
        let extra = Extra {
            clear: self.clear.resolve(false, parent.clears(), |v| v),
            opacity: self.opacity.resolve(1., parent.opacity(), |v| v),
            shadows: match self.shadow {
                Choice::Inherit => parent.shadows().into(),
                Choice::Value(Some(layers)) => shadow::resolve(&layers, output, rem),
                _ => Box::default(),
            },
            generated: None,
            raise: inline_shift::raise(self.raise, parent, output, rem),
        };
        (extra != Extra::default()).then(|| Box::new(extra))
    }
}

/// Every element inherits visibility, so its value shares the packed line
/// tags instead of the optional storage above.
pub(super) fn hidden(style: &Specified, parent: &Computed) -> bool {
    let extra = style.visual.as_ref().and_then(|v| v.extra.as_ref());
    let choice = extra.and_then(|e| e.hidden).unwrap_or(Choice::Inherit);
    choice.resolve(false, parent.hidden(), |v| v)
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Extra {
    clear: bool,
    opacity: f64,
    shadows: Box<[Shadow]>,
    generated: Option<Generated>,
    // Kept only for an explicit inherit.
    raise: Length,
}

impl Default for Extra {
    fn default() -> Self {
        Self {
            clear: false,
            opacity: 1.,
            shadows: Box::default(),
            generated: None,
            raise: Length::Px(0.),
        }
    }
}

impl Computed {
    fn extra(&self) -> Option<&Extra> {
        self.effects()?.extra.as_deref()
    }

    pub(super) fn raise(&self) -> Length {
        self.extra().map_or(Length::Px(0.), |e| e.raise)
    }

    /// Start below every float of the same formatting context.
    pub(crate) fn clears(&self) -> bool {
        self.extra().is_some_and(|e| e.clear)
    }

    /// Opacity of the element and its contents as one group, from 0 to 1.
    pub fn opacity(&self) -> f64 {
        self.extra().map_or(1., |e| e.opacity)
    }

    /// Outer shadows in source order. The first one paints on top.
    pub fn shadows(&self) -> &[Shadow] {
        self.extra().map_or(&[], |e| &e.shadows)
    }

    pub(crate) fn generated(&self) -> Option<&Generated> {
        self.extra()?.generated.as_ref()
    }

    pub(super) fn set_generated(&mut self, value: Generated) {
        let effects = self.effects_mut().expect("generated text carries a mark");
        effects.extra.get_or_insert_with(Default::default).generated = Some(value);
    }
}
