//! The two generated boxes a selector can name after its subject.
use super::super::token::Token::{self, Delim, Name, Space};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::css) enum Side {
    Before,
    After,
}

/// Split a trailing `::before` or `::after`, in either colon form, from one
/// trimmed selector. Any other pseudo-element stays in the tokens, where the
/// compound grammar rejects the whole list.
pub(super) fn split<'a, 's>(tokens: &'s [Token<'a>]) -> (Cow<'s, [Token<'a>]>, Option<Side>) {
    let [head @ .., Delim(':'), Name(name)] = tokens else {
        return (tokens.into(), None);
    };
    let side = if name.eq_ignore_ascii_case("before") {
        Side::Before
    } else if name.eq_ignore_ascii_case("after") {
        Side::After
    } else {
        return (tokens.into(), None);
    };
    let head = head.strip_suffix(&[Delim(':')]).unwrap_or(head);
    // A bare pseudo-element belongs to every element that its combinator
    // reaches. Spell the universal subject out for the ordinary parser.
    let bare = matches!(head.last(), None | Some(Space | Delim('>')));
    let head = if bare {
        let mut subject = head.to_vec();
        subject.push(Delim('*'));
        subject.into()
    } else {
        head.into()
    };
    (head, Some(side))
}
