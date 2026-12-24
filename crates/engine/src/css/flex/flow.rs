//! Flexible lengths and line direction, including both shorthands.
use super::parse::{keyword, wide};
use super::{Choice, Direction, Measure, Property, Size, Wrap};
use crate::css::token::Token::{self, Number, Space};

pub(super) fn factor(tokens: &[Token<'_>]) -> Option<f64> {
    match tokens {
        [Number(n, "")] if *n >= 0. => Some(*n),
        _ => None,
    }
}

pub(super) fn basis(tokens: &[Token<'_>]) -> Option<Size> {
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

pub(super) fn factors(tokens: &[Token<'_>]) -> Option<Property> {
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

fn wrap(tokens: &[Token<'_>]) -> Option<Wrap> {
    keyword(
        tokens,
        &[
            ("nowrap", Wrap::None),
            ("wrap", Wrap::Forward),
            ("wrap-reverse", Wrap::Reverse),
        ],
    )
}

// Longhands leave the other component alone. The shorthand takes both in
// either order and resets the one it omits.
pub(super) fn flow(name: &str, tokens: &[Token<'_>]) -> Option<Property> {
    let (sets_direction, sets_wrap) = (name != "flex-wrap", name != "flex-direction");
    if let Some(value) = wide::<()>(tokens) {
        let inherits = matches!(value, Choice::Inherit);
        let direction = if inherits {
            Choice::Inherit
        } else {
            Choice::Initial
        };
        let wrap = if inherits {
            Choice::Inherit
        } else {
            Choice::Initial
        };
        return Some(Property::Flow(
            sets_direction.then_some(direction),
            sets_wrap.then_some(wrap),
        ));
    }
    let (mut first, mut second) = (None, None);
    for part in tokens.split(|t| *t == Space).filter(|p| !p.is_empty()) {
        if sets_direction && first.is_none() && direction(part).is_some() {
            first = direction(part);
        } else if sets_wrap && second.is_none() {
            second = Some(wrap(part)?);
        } else {
            return None;
        }
    }
    if first.is_none() && second.is_none() {
        return None;
    }
    Some(Property::Flow(
        sets_direction.then_some(first.map_or(Choice::Initial, Choice::Value)),
        sets_wrap.then_some(second.map_or(Choice::Initial, Choice::Value)),
    ))
}
