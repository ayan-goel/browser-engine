//! Grid lines by number or span, and the inline-axis item keywords.
use super::{Choice, Line, MAX_TRACKS};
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

fn line(tokens: &[Token<'_>]) -> Option<Line> {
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

pub(super) fn single(tokens: &[Token<'_>]) -> Option<Choice<Line>> {
    wide(tokens).or_else(|| line(tokens).map(Choice::Value))
}

pub(super) fn pair(tokens: &[Token<'_>]) -> Option<[Option<Choice<Line>>; 2]> {
    // A wide keyword owns both edges. Mixed lists fall through and fail.
    if let Some(value) = wide(tokens) {
        return Some([Some(value); 2]);
    }
    let mut parts = tokens.split(|t| *t == Delim('/')).map(trim);
    let start = line(parts.next()?)?;
    let end = parts.next().map_or(Some(Line::Auto), line)?;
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
