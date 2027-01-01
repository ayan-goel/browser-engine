//! `clip-path: inset()`, the one basic shape that cuts along the axes.
use super::{
    Computed, Edges, Length,
    declaration::Choice,
    token::{Token, tokenize, trim},
    units::{self, Measure},
};
use crate::layout::Rect;

#[derive(Clone, Copy)]
pub(super) struct Crop([Measure; 4]);

impl Crop {
    pub fn parse(tokens: &[Token<'_>]) -> Option<Choice<Option<Self>>> {
        Choice::parse(tokens, false, |values| match values {
            [Token::Name(s)] if s.eq_ignore_ascii_case("none") => Some(None),
            [Token::Function(name, body)] if name.eq_ignore_ascii_case("inset") => {
                let tokens = tokenize(body);
                // The corners stay square, which shows a little more.
                let round =
                    |t: &Token<'_>| matches!(t, Token::Name(s) if s.eq_ignore_ascii_case("round"));
                let end = tokens.iter().position(round).unwrap_or(tokens.len());
                let sides: Option<Vec<_>> = trim(&tokens[..end])
                    .split(|t| *t == Token::Space)
                    .filter(|part| !part.is_empty())
                    .map(|part| match part {
                        // Only the tokens outside a function were converted.
                        [Token::Number(n, unit)] => {
                            let (n, unit) = units::replace(*n, unit).unwrap_or((*n, unit));
                            Measure::parse(Token::Number(n, unit))
                        }
                        _ => None,
                    })
                    .collect();
                Some(Some(Self(match sides?[..] {
                    [a] => [a; 4],
                    [a, b] => [a, b, a, b],
                    [a, b, c] => [a, b, c, b],
                    [a, b, c, d] => [a, b, c, d],
                    _ => return None,
                })))
            }
            _ => None,
        })
    }

    pub fn resolve(self, font: f64, rem: f64) -> Edges<Length> {
        let side = |m| match m {
            Measure::Percent(p) => Length::Percent(p),
            other => Length::Px(other.pixels(font, rem)),
        };
        self.0.map(side).into()
    }
}

impl Computed {
    /// The part of a border box that shows, with everything inside it.
    ///
    /// Pages start a box at nothing and let a script open it. None runs
    /// here, so a box that would vanish stays whole.
    pub(crate) fn cropped(&self, rect: Rect) -> Option<Rect> {
        let edges = self.crop()?;
        let side = |length: Length, basis| length.pixels(Some(basis)).filter(|n| n.is_finite());
        let (left, top) = (side(edges.left, rect.width)?, side(edges.top, rect.height)?);
        let (right, bottom) = (
            side(edges.right, rect.width)?,
            side(edges.bottom, rect.height)?,
        );
        let (width, height) = (rect.width - left - right, rect.height - top - bottom);
        (width > 0. && height > 0.).then_some(Rect {
            x: rect.x + left,
            y: rect.y + top,
            width,
            height,
        })
    }
}
