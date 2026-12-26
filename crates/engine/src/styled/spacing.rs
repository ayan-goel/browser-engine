//! Text effects and first-line indentation shared by every line builder.
use super::*;
use crate::layout::{Case, Effect, ends_inside};
use inline::{Part, Span};

// Tab stops use the block's space, including its added advances.
#[derive(Clone, Copy)]
pub(super) struct Strut {
    pub font: Font,
    pub extra: f64,
}

impl Computed {
    pub(super) fn text_width(&self, text: &str, measure: Measure<'_>) -> f64 {
        match self.text_effect() {
            Some(effect) => effect.measure(text, self.font, measure),
            None => measure(text, self.font),
        }
    }

    pub(super) fn owned_effect(&self) -> Option<Box<Effect>> {
        self.text_effect().map(|effect| Box::new(*effect))
    }
}

impl Inline<'_> {
    pub fn effect(&self) -> Option<Effect> {
        let effect = self.voice?.0.effect;
        (effect != Effect::default()).then_some(Effect {
            inside: self.inside,
            ..effect
        })
    }

    pub fn shift(&self) -> f64 {
        self.voice.map_or(0., |voice| voice.0.shift)
    }

    pub fn marker_effect(&self) -> Effect {
        marker::effect(self.voice.map(|voice| &voice.0.effect))
    }

    pub fn measure(&self, text: &str, measure: Measure<'_>) -> f64 {
        match self.effect() {
            Some(effect) => effect.measure(text, self.font, measure),
            None => measure(text, self.font),
        }
    }

    fn capitalizes(&self) -> bool {
        self.voice
            .is_some_and(|voice| voice.0.effect.case == Case::Capitalize)
    }

    /// Style the remainder of a run cut inside a word.
    pub fn after(mut self, text: &str) -> Self {
        if self.capitalizes() {
            self.inside = ends_inside(text).unwrap_or(self.inside);
        }
        self
    }

    /// Continue a word across inline edges. The pending group starts after
    /// every soft break, so nothing before it can hold an unfinished word.
    pub fn following(mut self, spans: &[Span<'_>]) -> Self {
        if self.capitalizes() {
            self.inside = spans
                .iter()
                .rev()
                .find_map(|span| match &span.part {
                    Part::Start(_) | Part::End | Part::Origin { .. } | Part::Indent => None,
                    Part::Text(text, _) => ends_inside(text),
                    // A column always contains visible base text.
                    Part::Ruby(_) => Some(true),
                    _ => Some(false),
                })
                .unwrap_or(false);
        }
        self
    }
}
