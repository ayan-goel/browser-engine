use super::{
    Align, Choice, Content, Measure, Property,
    flow::{basis, factor, factors, flow},
};
use crate::css::token::{
    Token::{self, EscapedName, Name, Space},
    escaped,
};

// The unlayered fixture cascade has no UA flex declarations, so both
// rollback keywords select the initial value of these reset properties.
pub(in crate::css) fn wide<T>(tokens: &[Token<'_>]) -> Option<Choice<T>> {
    let [Name(word) | EscapedName(word)] = tokens else {
        return None;
    };
    if escaped::matches(word, "inherit") {
        return Some(Choice::Inherit);
    }
    ["initial", "unset", "revert", "revert-layer"]
        .iter()
        .any(|v| escaped::matches(word, v))
        .then_some(Choice::Initial)
}

pub(in crate::css) fn keyword<T: Copy>(tokens: &[Token<'_>], names: &[(&str, T)]) -> Option<T> {
    let [Name(word) | EscapedName(word)] = tokens else {
        return None;
    };
    names
        .iter()
        .find_map(|&(name, value)| escaped::matches(word, name).then_some(value))
}

fn gap(tokens: &[Token<'_>]) -> Option<Measure> {
    keyword(tokens, &[("normal", Measure::Px(0.))]).or_else(|| Measure::nonnegative(tokens))
}

fn gaps(tokens: &[Token<'_>]) -> Option<[Option<Choice<Measure>>; 2]> {
    // A wide keyword owns both axes. Mixed lists fall through and fail.
    if let Some(value) = wide(tokens) {
        return Some([Some(value); 2]);
    }
    let mut parts = tokens
        .split(|t| *t == Space)
        .filter(|part| !part.is_empty());
    let row = gap(parts.next()?)?;
    let column = parts.next().map_or(Some(row), gap)?;
    parts
        .next()
        .is_none()
        .then_some([row, column].map(|v| Some(Choice::Value(v))))
}

fn content(tokens: &[Token<'_>]) -> Option<Content> {
    keyword(
        tokens,
        &[
            ("normal", Content::Normal),
            // Lines stretch by default and items never do on the main axis.
            ("stretch", Content::Normal),
            ("start", Content::Start),
            ("end", Content::End),
            ("left", Content::Left),
            ("right", Content::Right),
            ("flex-start", Content::FlexStart),
            ("flex-end", Content::FlexEnd),
            ("center", Content::Center),
            ("space-between", Content::Between),
            ("space-around", Content::Around),
            ("space-evenly", Content::Evenly),
        ],
    )
}

pub(in crate::css) fn align(tokens: &[Token<'_>]) -> Option<Align> {
    // Comments may leave several adjacent spaces between the two words.
    let mut parts = tokens
        .split(|t| *t == Space)
        .filter(|part| !part.is_empty());
    let first = parts.next()?;
    if let Some(second) = parts.next() {
        let pair = keyword(first, &[("first", ())]).and(keyword(second, &[("baseline", ())]));
        return pair
            .filter(|()| parts.next().is_none())
            .map(|()| Align::Baseline);
    }
    keyword(
        tokens,
        &[
            ("normal", Align::Normal),
            ("stretch", Align::Stretch),
            ("start", Align::Start),
            ("end", Align::End),
            // All supported items share the container's writing mode.
            ("self-start", Align::Start),
            ("self-end", Align::End),
            ("flex-start", Align::FlexStart),
            ("flex-end", Align::FlexEnd),
            ("center", Align::Center),
            ("baseline", Align::Baseline),
        ],
    )
}

fn choice<T>(
    tokens: &[Token<'_>],
    parse: impl FnOnce(&[Token<'_>]) -> Option<T>,
) -> Option<Choice<T>> {
    wide(tokens).or_else(|| parse(tokens).map(Choice::Value))
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        Some(match name {
            "gap" => Self::Gap(gaps(tokens)?),
            "row-gap" => Self::Gap([Some(choice(tokens, gap)?), None]),
            "column-gap" => Self::Gap([None, Some(choice(tokens, gap)?)]),
            "justify-content" => Self::Justify(choice(tokens, content)?),
            "align-items" => Self::Items(choice(tokens, align)?),
            "align-self" => Self::Own(choice(tokens, |v| {
                keyword(v, &[("auto", Align::Auto)]).or_else(|| align(v))
            })?),
            "order" => Self::Order(choice(tokens, |v| {
                let [Token::Number(n, "")] = v else {
                    return None;
                };
                // Saturate outside the signed range. Wrapping would put a
                // large positive order ahead of every negative item.
                (n.fract() == 0.).then_some(*n as i32)
            })?),
            "flex" => factors(tokens)?,
            "flex-grow" => Self::Grow(choice(tokens, factor)?),
            "flex-shrink" => Self::Shrink(choice(tokens, factor)?),
            "flex-direction" | "flex-wrap" | "flex-flow" => flow(name, tokens)?,
            "align-content" => Self::Lines(choice(tokens, |v| {
                content(v).filter(|v| !matches!(v, Content::Left | Content::Right))
            })?),
            "place-content" => {
                let mut parts = tokens.split(|t| *t == Space).filter(|p| !p.is_empty());
                let first = parts.next()?;
                let second = parts.next().unwrap_or(first);
                if parts.next().is_some() {
                    return None;
                }
                Self::Contents(choice(first, content)?, choice(second, content)?)
            }
            "flex-basis" => Self::Basis(choice(tokens, basis)?),
            _ => return None,
        })
    }
}
