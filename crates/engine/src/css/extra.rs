//! Rare box values. One pointer in the optional effects holds them all, so
//! other decorated elements never carry the individual fields.
use super::{
    Computed,
    declaration::{Choice, Specified},
    generated::Generated,
    token::Token::{self, Name},
};

#[derive(Clone, Copy)]
pub(super) enum Property {
    Clear(Choice<bool>),
    Hidden(Choice<bool>),
}

#[derive(Default)]
pub(super) struct Draft {
    clear: Choice<bool>,
    // Absent means undeclared, which inherits.
    hidden: Option<Choice<bool>>,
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
        match *self {
            Self::Clear(value) => draft.clear = value,
            Self::Hidden(value) => draft.hidden = Some(value),
        }
    }
}

impl Draft {
    pub fn resolve(self, parent: &Computed) -> Option<Box<Extra>> {
        let extra = Extra {
            clear: self.clear.resolve(false, parent.clears(), |v| v),
            generated: None,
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

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Extra {
    clear: bool,
    generated: Option<Generated>,
}

impl Computed {
    fn extra(&self) -> Option<&Extra> {
        self.effects()?.extra.as_deref()
    }

    /// Start below every float of the same formatting context.
    pub(crate) fn clears(&self) -> bool {
        self.extra().is_some_and(|e| e.clear)
    }

    pub(crate) fn generated(&self) -> Option<&Generated> {
        self.extra()?.generated.as_ref()
    }

    pub(super) fn set_generated(&mut self, value: Generated) {
        let effects = self.effects_mut().expect("generated text carries a mark");
        effects.extra.get_or_insert_with(Default::default).generated = Some(value);
    }
}
