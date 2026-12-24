use super::{Align, Choice, Content, Direction, Measure, Property, Size};
use crate::css::token::{
    Token::{self, EscapedName, Name, Number, Space},
    escaped,
};

// The unlayered fixture cascade has no UA flex declarations, so both
// rollback keywords select the initial value of these reset properties.
pub(super) fn wide<T>(tokens: &[Token<'_>]) -> Option<Choice<T>> {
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

pub(super) fn keyword<T: Copy>(tokens: &[Token<'_>], names: &[(&str, T)]) -> Option<T> {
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
            // No flex item stretches along the main axis.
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

fn align(tokens: &[Token<'_>]) -> Option<Align> {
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

fn factor(tokens: &[Token<'_>]) -> Option<f64> {
    match tokens {
        [Number(n, "")] if *n >= 0. => Some(*n),
        _ => None,
    }
}

fn basis(tokens: &[Token<'_>]) -> Option<Size> {
    keyword(tokens, &[("auto", Size::Auto), ("content", Size::Content)])
        .or_else(|| Measure::nonnegative(tokens).map(Size::Length))
}

fn direction(tokens: &[Token<'_>]) -> Option<Direction> {
    keyword(
        tokens,
        &[
            ("row", Direction::Row),
            ("row-reverse", Direction::RowReverse),
            ("column", Direction::Column),
            ("column-reverse", Direction::ColumnReverse),
        ],
    )
}

fn factors(tokens: &[Token<'_>]) -> Option<Property> {
    let set = |grow, shrink, size| {
        Property::Factors(
            Choice::Value(grow),
            Choice::Value(shrink),
            Choice::Value(size),
        )
    };
    if let Some(value) = wide::<f64>(tokens) {
        return Some(match value {
            Choice::Inherit => Property::Factors(Choice::Inherit, Choice::Inherit, Choice::Inherit),
            _ => Property::Factors(Choice::Initial, Choice::Initial, Choice::Initial),
        });
    }
    if keyword(tokens, &[("none", ())]).is_some() {
        return Some(set(0., 0., Size::Auto));
    }
    let mut parts = tokens
        .split(|t| *t == Space)
        .filter(|part| !part.is_empty())
        .peekable();
    let (mut flexible, mut size) = (None, None);
    while let Some(part) = parts.next() {
        // A bare zero is a factor until both factors precede it.
        if flexible.is_none()
            && let Some(grow) = factor(part)
        {
            let shrink = parts.next_if(|p| factor(p).is_some());
            flexible = Some((grow, shrink.and_then(factor).unwrap_or(1.)));
        } else if size.is_none() {
            size = Some(basis(part)?);
        } else {
            return None;
        }
    }
    if flexible.is_none() && size.is_none() {
        return None;
    }
    // An omitted basis is zero here, unlike the longhand's initial value.
    let (grow, shrink) = flexible.unwrap_or((1., 1.));
    Some(set(
        grow,
        shrink,
        size.unwrap_or(Size::Length(Measure::Px(0.))),
    ))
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
            "flex" => factors(tokens)?,
            "flex-grow" => Self::Grow(choice(tokens, factor)?),
            "flex-shrink" => Self::Shrink(choice(tokens, factor)?),
            "flex-direction" => Self::Direction(choice(tokens, direction)?),
            "flex-basis" => Self::Basis(choice(tokens, basis)?),
            _ => return None,
        })
    }
}
