//! Rare box values. One pointer in the optional effects holds them all, so
//! other decorated elements never carry the individual fields.
use super::{
    Aspect, Computed, Edges, Length,
    clear::Sides,
    crop,
    declaration::{Choice, Specified},
    decoration,
    generated::Generated,
    inline_shift, object, shadow,
    token::Token::{self, Name, Number},
    units::Measure,
};
use crate::layout::Shadow;

#[derive(Clone)]
pub(super) enum Property {
    Aspect(Choice<Aspect>),
    Fit(Choice<object::Fit>),
    Position(Choice<object::Position>),
    Clear(Choice<Sides>),
    Hidden(Choice<bool>),
    Opacity(Choice<f64>),
    Shadow(Choice<shadow::List>),
    Ellipsis(Choice<bool>),
    Clamp(Choice<Option<u16>>),
    Crop(Choice<Option<crop::Crop>>),
}

#[derive(Default)]
pub(super) struct Draft {
    aspect: Option<Choice<Aspect>>,
    object: object::Draft,
    pub clear: Choice<Sides>,
    // Absent means undeclared, which inherits.
    hidden: Option<Choice<bool>>,
    opacity: Choice<f64>,
    shadow: Choice<shadow::List>,
    ellipsis: Choice<bool>,
    clamp: Choice<Option<u16>>,
    crop: Choice<Option<crop::Crop>>,
    pub decoration: decoration::Draft,
    /// The length of a `vertical-align` without a keyword.
    pub raise: Choice<Measure>,
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        Some(match name {
            "aspect-ratio" => Self::Aspect(Aspect::parse(tokens)?),
            "object-fit" => Self::Fit(Choice::parse(tokens, false, object::Fit::parse)?),
            "object-position" => {
                Self::Position(Choice::parse(tokens, false, object::Position::parse)?)
            }
            "clear" => Self::Clear(Choice::parse(tokens, false, Sides::parse)?),
            "opacity" => Self::Opacity(Choice::parse(tokens, false, |v| {
                let value = match v {
                    [Number(n, "")] => *n,
                    [Number(n, "%")] => n / 100.,
                    _ => return None,
                };
                Some(value.clamp(0., 1.))
            })?),
            "box-shadow" => Self::Shadow(shadow::parse(tokens)?),
            "text-overflow" => Self::Ellipsis(Choice::parse(tokens, false, |v| match v {
                [Name(s)] if s.eq_ignore_ascii_case("clip") => Some(false),
                // A mark of the page's own means the same.
                [Name(s)] => s.eq_ignore_ascii_case("ellipsis").then_some(true),
                [Token::Quoted(_)] => Some(true),
                _ => None,
            })?),
            "line-clamp" => Self::Clamp(Choice::parse(tokens, false, |v| match v {
                [Name(s)] => s.eq_ignore_ascii_case("none").then_some(None),
                [Number(n, "")] if *n >= 1. && n.fract() == 0. => Some(Some(n.min(9999.) as u16)),
                _ => None,
            })?),
            "clip-path" => Self::Crop(crop::Crop::parse(tokens)?),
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
            Self::Aspect(value) => draft.aspect = Some(*value),
            Self::Fit(value) => draft.object.fit = *value,
            Self::Position(value) => draft.object.position = *value,
            Self::Clear(value) => draft.clear = *value,
            Self::Hidden(value) => draft.hidden = Some(*value),
            Self::Opacity(value) => draft.opacity = *value,
            Self::Shadow(value) => draft.shadow = value.clone(),
            Self::Ellipsis(value) => draft.ellipsis = *value,
            Self::Clamp(value) => draft.clamp = *value,
            Self::Crop(value) => draft.crop = *value,
        }
    }
}

impl Draft {
    /// The same declarations for a part of a drawing.
    pub fn drawn(&self, out: &mut String) {
        if let Some(Choice::Value(hidden)) = self.hidden {
            *out += if hidden {
                "visibility:hidden;"
            } else {
                "visibility:visible;"
            };
        }
        if let Choice::Value(opacity) = self.opacity {
            *out += &format!("opacity:{opacity};");
        }
    }

    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Option<Box<Extra>> {
        let extra = Extra {
            aspect: self.aspect.map_or(Aspect::Hint, |choice| {
                choice.resolve(Aspect::Auto, parent.aspect(), |v| v)
            }),
            object: self.object.resolve(output, parent, rem),
            clear: self.clear.resolve(Sides::NONE, parent.clears(), |v| v),
            opacity: self.opacity.resolve(1., parent.opacity(), |v| v),
            shadows: match self.shadow {
                Choice::Inherit => parent.shadows().into(),
                Choice::Value(Some(layers)) => shadow::resolve(&layers, output, rem),
                _ => Box::default(),
            },
            ellipsis: self.ellipsis.resolve(false, parent.cut().0, |v| v),
            clamp: self.clamp.resolve(None, parent.cut().1, |v| v),
            crop: self.crop.resolve(None, parent.crop().map(Box::new), |v| {
                v.map(|crop| Box::new(crop.resolve(output.font.size, rem)))
            }),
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
    aspect: Aspect,
    object: Option<Box<object::Object>>,
    clear: Sides,
    opacity: f64,
    shadows: Box<[Shadow]>,
    ellipsis: bool,
    clamp: Option<u16>,
    crop: Option<Box<Edges<Length>>>,
    generated: Option<Generated>,
    // Kept only for an explicit inherit.
    raise: Length,
}

impl Default for Extra {
    fn default() -> Self {
        Self {
            aspect: Aspect::Hint,
            object: None,
            clear: Sides::NONE,
            opacity: 1.,
            shadows: Box::default(),
            ellipsis: false,
            clamp: None,
            crop: None,
            generated: None,
            raise: Length::Px(0.),
        }
    }
}

impl Computed {
    fn extra(&self) -> Option<&Extra> {
        self.effects()?.extra.as_deref()
    }

    pub(crate) fn aspect(&self) -> Aspect {
        self.extra().map_or(Aspect::Hint, |e| e.aspect)
    }

    pub(crate) fn object(&self) -> Option<&object::Object> {
        self.extra()?.object.as_deref()
    }

    pub(crate) fn raise(&self) -> Length {
        self.extra().map_or(Length::Px(0.), |e| e.raise)
    }

    /// Start below these floats of the same formatting context.
    pub(crate) fn clears(&self) -> Sides {
        self.extra().map_or(Sides::NONE, |e| e.clear)
    }

    /// Opacity of the element and its contents as one group, from 0 to 1.
    pub fn opacity(&self) -> f64 {
        self.extra().map_or(1., |e| e.opacity)
    }

    /// How a block shortens its lines: with an ellipsis where one is too
    /// wide, and after so many of them. Both need a box that clips.
    pub(crate) fn cut(&self) -> (bool, Option<u16>) {
        let clips = self.overflow() != super::Overflow::Visible;
        let extra = self.extra().filter(|_| clips);
        extra.map_or((false, None), |e| (e.ellipsis, e.clamp))
    }

    pub(crate) fn crop(&self) -> Option<Edges<Length>> {
        self.extra()?.crop.as_deref().copied()
    }

    /// Outer shadows in source order. The first one paints on top.
    pub fn shadows(&self) -> &[Shadow] {
        self.extra().map_or(&[], |e| &e.shadows)
    }

    /// The element that a generated box belongs to.
    pub fn owner(&self) -> Option<crate::html::NodeId> {
        self.generated().map(|source| source.owner)
    }

    pub(crate) fn generated(&self) -> Option<&Generated> {
        self.extra()?.generated.as_ref()
    }

    pub(super) fn set_generated(&mut self, value: Generated) {
        let effects = self.effects_mut().expect("generated text carries a mark");
        effects.extra.get_or_insert_with(Default::default).generated = Some(value);
    }
}
