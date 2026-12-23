use super::{
    Computed, Length,
    declaration::Choice,
    token::{Token, trim},
    units::Measure,
};
use crate::layout::{Curve, Rect};

#[derive(Clone, Copy)]
pub(super) struct Radius([Measure; 2]);

impl Radius {
    pub fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        Choice::parse(tokens, false, |values| {
            let mut axes = values.split(|t| *t == Token::Delim('/'));
            let x = Measure::nonnegative(trim(axes.next()?))?;
            let y = match axes.next() {
                None => x,
                Some(t) => Measure::nonnegative(trim(t))?,
            };
            axes.next().is_none().then_some(Self([x, y]))
        })
    }

    pub fn resolve(self, font: f64, rem: f64) -> Option<[Length; 2]> {
        let pair = self.0.map(|m| match m {
            Measure::Percent(p) => Length::Percent(p),
            other => Length::Px(other.pixels(font, rem)),
        });
        (pair != [Length::Px(0.); 2]).then_some(pair)
    }
}

impl Computed {
    pub(crate) fn curve(&self, rect: Rect) -> Option<Curve> {
        let [x, y] = self.effects()?.radius?;
        if !(rect.width > 0. && rect.height > 0.) {
            return None;
        }
        let rx = x.pixels(Some(rect.width))?;
        let ry = y.pixels(Some(rect.height))?;
        if !(rx > 0. && ry > 0. && rx.is_finite() && ry.is_finite()) {
            return None;
        }
        // Shorten both axes together when adjacent corners would overlap.
        // Store fractions so zoom and transforms scale the same silhouette.
        let factor = 1.0_f64
            .min(0.5 * rect.width / rx)
            .min(0.5 * rect.height / ry);
        Some(Curve::new(
            rx * factor / rect.width,
            ry * factor / rect.height,
        ))
    }
}
