//! `@supports`. The honest answer comes from the parsers themselves.
use super::media::condition;
use crate::css::{
    declaration::accepts,
    selector::{self, tree::Tree},
    token::{
        Token::{self, *},
        tokenize,
    },
    typography::Faces,
};

pub(super) fn matches(tokens: &[Token<'_>], tree: &Tree<'_>, faces: &Faces) -> bool {
    let test = |body: &[Token<'_>]| match body {
        [Function(name, argument)] if name.eq_ignore_ascii_case("selector") => {
            let tokens = tokenize(argument);
            let place = selector::Place::new(tree, None);
            Some(selector::list(&tokens, place).is_some())
        }
        // No web font format or technology beyond the bundled faces.
        [Function(..)] => Some(false),
        [Name(_) | EscapedName(_), ..] => Some(accepts(body, faces)),
        _ => None,
    };
    condition(tokens, 0, &test) == Some(true)
}
