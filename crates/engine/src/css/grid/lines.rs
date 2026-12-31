//! Grid lines by number or span, and the inline-axis item keywords.
use super::{Choice, Line, MAX_TRACKS, names::Written};
use crate::css::{
    Align,
    flex::{align, keyword, wide},
    token::{
        Token::{self, Delim, Number, Space},
        trim,
    },
};

fn integer(token: Token<'_>) -> Option<i32> {
    // Zero names no line. Saturate the rest, since placement clamps every
    // area to the same bounded grid anyway.
    match token {
        Number(n, "") if n.fract() == 0. && n != 0. => Some(n as i32),
        _ => None,
    }
}

fn line(tokens: &[Token<'_>]) -> Option<Written> {
    known(tokens).map(Written::Known).or_else(|| named(tokens))
}

/// A line by its name, with an optional count of equal names before it.
fn named(tokens: &[Token<'_>]) -> Option<Written> {
    let mut name = None;
    let mut nth = None;
    for token in tokens.iter().filter(|t| **t != Space) {
        let twice = match token {
            Token::Name(word)
                if ![
                    "span", "auto", "inherit", "initial", "unset", "revert", "default",
                ]
                .iter()
                .any(|k| word.eq_ignore_ascii_case(k)) =>
            {
                name.replace(*word).is_some()
            }
            token => nth.replace(integer(*token)?).is_some(),
        };
        if twice {
            return None;
        }
    }
    Some(Written::Named(name?.into(), nth.unwrap_or(1)))
}

/// Four edges in the order top, left, bottom, right. A missing one repeats
/// the name opposite to it and is automatic otherwise.
pub(super) fn area(tokens: &[Token<'_>]) -> Option<[Choice<Written>; 4]> {
    if let Some(value) = wide::<Written>(tokens) {
        return Some([value.clone(), value.clone(), value.clone(), value]);
    }
    let parts: Option<Vec<_>> = tokens
        .split(|t| *t == Delim('/'))
        .map(|part| line(trim(part)))
        .collect();
    let parts = parts.filter(|parts| parts.len() <= 4)?;
    let or = |at: usize, other: &Written| match parts.get(at) {
        Some(line) => line.clone(),
        None if matches!(other, Written::Named(..)) => other.clone(),
        None => Written::Known(Line::Auto),
    };
    let top = parts[0].clone();
    let left = or(1, &top);
    let bottom = or(2, &top);
    let right = or(3, &left);
    Some([top, left, bottom, right].map(Choice::Value))
}

fn known(tokens: &[Token<'_>]) -> Option<Line> {
    if keyword(tokens, &[("auto", ())]).is_some() {
        return Some(Line::Auto);
    }
    let span = |token| keyword(&[token], &[("span", ())]).is_some();
    let mut parts = tokens.iter().filter(|t| **t != Space);
    let first = *parts.next()?;
    let Some(&second) = parts.next() else {
        return integer(first).map(Line::Number);
    };
    if parts.next().is_some() {
        return None;
    }
    let count = match (span(first), span(second)) {
        (true, false) => integer(second)?,
        (false, true) => integer(first)?,
        _ => return None,
    };
    (count > 0).then(|| Line::Span(count.min(MAX_TRACKS as i32) as u16))
}

pub(super) fn single(tokens: &[Token<'_>]) -> Option<Choice<Written>> {
    wide(tokens).or_else(|| line(tokens).map(Choice::Value))
}

pub(super) fn pair(tokens: &[Token<'_>]) -> Option<[Option<Choice<Written>>; 2]> {
    // A wide keyword owns both edges. Mixed lists fall through and fail.
    if let Some(value) = wide::<Written>(tokens) {
        return Some([Some(value.clone()), Some(value)]);
    }
    let mut parts = tokens.split(|t| *t == Delim('/')).map(trim);
    let start = line(parts.next()?)?;
    let end = match parts.next() {
        Some(part) => line(part)?,
        // One name stands for both edges of its area.
        None if matches!(start, Written::Named(..)) => start.clone(),
        None => Written::Known(Line::Auto),
    };
    parts
        .next()
        .is_none()
        .then_some([start, end].map(|v| Some(Choice::Value(v))))
}

pub(super) fn justify(tokens: &[Token<'_>], own: bool) -> Option<Choice<Align>> {
    let edge = || {
        // Only horizontal LTR is supported, so both sides are fixed.
        keyword(tokens, &[("left", Align::Start), ("right", Align::End)])
            .or_else(|| keyword(tokens, &[("auto", Align::Auto)]).filter(|_| own))
            .or_else(|| align(tokens))
    };
    wide(tokens).or_else(|| edge().map(Choice::Value))
}
