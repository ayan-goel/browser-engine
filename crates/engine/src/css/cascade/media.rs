use crate::css::{
    INITIAL_SIZE,
    token::{
        Token::{self, *},
        tokenize, trim,
    },
    units::Measure,
};

// Reentering a matched sheet scans its body again. Limit both the stack
// and the number of scans per source byte, even for tiny nested headers.
pub(super) const MAX_DEPTH: usize = 4;
const MAX_CHOICES: usize = 16;
const MAX_FEATURES: usize = 8;
const MAX_FEATURE_BYTES: usize = 256;

pub(super) fn matches(query: &[Token<'_>], width: f64) -> bool {
    // Count empty and invalid arms too. A valid prefix cannot bypass the
    // list limit, and commas inside a balanced group never split a choice.
    let mut matched = false;
    for (index, arm) in query.split(|t| *t == Delim(',')).enumerate() {
        if index == MAX_CHOICES {
            return false;
        }
        matched = matched || choice(trim(arm), width);
    }
    matched
}

fn choice(mut tokens: &[Token<'_>], width: f64) -> bool {
    if let [Name(kind), rest @ ..] = tokens {
        if !kind.eq_ignore_ascii_case("screen") && !kind.eq_ignore_ascii_case("all") {
            return false;
        }
        if rest.is_empty() {
            return true;
        }
        let Some(tail) = conjunction(rest) else {
            return false;
        };
        tokens = tail;
    }
    for _ in 0..MAX_FEATURES {
        let [Group(body), rest @ ..] = tokens else {
            return false;
        };
        if !feature(body, width) {
            return false;
        }
        if rest.is_empty() {
            return true;
        }
        let Some(tail) = conjunction(rest) else {
            return false;
        };
        tokens = tail;
    }
    false
}

fn conjunction<'a, 's>(tokens: &'s [Token<'a>]) -> Option<&'s [Token<'a>]> {
    let [Name(and), rest @ ..] = trim(tokens) else {
        return None;
    };
    and.eq_ignore_ascii_case("and").then(|| trim(rest))
}

fn feature(body: &str, width: f64) -> bool {
    // Bound secondary tokenization before allocating, including comments.
    if body.len() > MAX_FEATURE_BYTES {
        return false;
    }
    let tokens = tokenize(body);
    let [Name(name), rest @ ..] = trim(&tokens) else {
        return false;
    };
    let [Delim(':'), value @ ..] = trim(rest) else {
        return false;
    };
    // Author sizes are unknown until the cascade runs. Both relative
    // units use the initial font, and overflow must not become a match.
    let limit = match Measure::nonnegative(trim(value)) {
        Some(Measure::Px(px)) => px,
        Some(Measure::Em(n) | Measure::Rem(n)) => n * INITIAL_SIZE,
        _ => return false,
    };
    limit.is_finite()
        && ((name.eq_ignore_ascii_case("min-width") && width >= limit)
            || (name.eq_ignore_ascii_case("max-width") && width <= limit)
            || (name.eq_ignore_ascii_case("width") && width == limit))
}
