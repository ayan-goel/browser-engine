//! `box-shadow` as a bounded list of outer shadows.
use super::{
    Computed,
    color::Color,
    declaration::Choice,
    token::Token::{self, *},
    units::Measure,
};
use crate::layout::Shadow;
use std::rc::Rc;

// Each layer paints separately. Utility sheets stack up to five.
const MAX_LAYERS: usize = 8;

pub(super) struct Layer {
    // Horizontal and vertical offset, blur and spread.
    lengths: [Measure; 4],
    color: Color,
}

pub(super) type List = Option<Rc<[Layer]>>;

pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Choice<List>> {
    Choice::parse(tokens, false, |values| {
        if let [Name(word)] = values
            && word.eq_ignore_ascii_case("none")
        {
            return Some(None);
        }
        let arms = values.split(|t| *t == Delim(','));
        let layers: Option<Vec<_>> = arms.map(layer).take(MAX_LAYERS + 1).collect();
        layers
            .filter(|layers| layers.len() <= MAX_LAYERS)
            .map(|layers| Some(layers.into()))
    })
}

fn layer(tokens: &[Token<'_>]) -> Option<Layer> {
    let mut lengths = [Measure::Px(0.); 4];
    let mut count = 0;
    let mut color = None;
    // A color may lead or trail the lengths but never divide them. Any
    // other word, including inset, fails as a color.
    let mut closed = false;
    for token in tokens.iter().filter(|t| **t != Space) {
        if let Number(..) = token {
            let value = Measure::parse(*token)?;
            let negative = matches!(token, Number(n, _) if *n < 0.);
            if closed
                || count == lengths.len()
                || matches!(value, Measure::Percent(_))
                || (count == 2 && negative)
            {
                return None;
            }
            lengths[count] = value;
            count += 1;
        } else {
            closed = count > 0;
            let parsed = Color::parse(std::slice::from_ref(token))?;
            if color.replace(parsed).is_some() {
                return None;
            }
        }
    }
    (count >= 2).then(|| Layer {
        lengths,
        color: color.unwrap_or(Color::Current),
    })
}

/// Transparent layers never paint. Drop them here so a utility sheet's
/// placeholder shadows cost nothing after the cascade.
pub(super) fn resolve(layers: &[Layer], output: &Computed, rem: f64) -> Box<[Shadow]> {
    let em = output.font.size;
    layers
        .iter()
        .map(|layer| {
            let color = layer.color.clone().resolve(output.color, em, rem);
            Shadow::new(layer.lengths.map(|m| m.pixels(em, rem)), color)
        })
        .filter(|shadow| shadow.color & 255 != 0)
        .collect()
}
