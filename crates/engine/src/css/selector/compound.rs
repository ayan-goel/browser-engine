use super::{Attribute, Child, Compound, Predicate, Specificity};
use crate::css::token::{
    Token::{self, *},
    identifier, tokenize, trim,
};

pub(super) struct Budget {
    attributes: usize,
    children: usize,
    arguments: usize,
}

impl Budget {
    pub(super) fn new() -> Self {
        Self {
            attributes: 16,
            children: 16,
            arguments: 32,
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Scope {
    depth: u8,
    under_not: bool,
}

enum Reject {
    Invalid,
    Limit,
}

impl<'a> Compound<'a> {
    pub(super) fn parse(
        tokens: &mut &[Token<'a>],
        score: &mut Specificity,
        remaining: &mut Budget,
    ) -> Option<Self> {
        Self::consume(tokens, score, remaining, Scope::default()).ok()
    }

    fn consume(
        tokens: &mut &[Token<'a>],
        score: &mut Specificity,
        remaining: &mut Budget,
        scope: Scope,
    ) -> Result<Self, Reject> {
        let mut part = Self::default();
        let before = tokens.len();
        match tokens {
            [Name(tag), tail @ ..] => {
                part.tag = Some(tag);
                *tokens = tail;
                score.2 += 1;
            }
            [Delim('*'), tail @ ..] => *tokens = tail,
            _ => {}
        }
        loop {
            match tokens {
                [Brackets(body), tail @ ..] => {
                    let test = Attribute::parse(body).ok_or(Reject::Invalid)?;
                    remaining.attributes =
                        remaining.attributes.checked_sub(1).ok_or(Reject::Limit)?;
                    part.predicates.push(Predicate::Attribute(test));
                    *tokens = tail;
                    score.1 += 1;
                }
                [Delim(':'), Name(pseudo), tail @ ..] if pseudo.eq_ignore_ascii_case("root") => {
                    part.root = true;
                    *tokens = tail;
                    score.1 += 1;
                }
                [Delim(':'), Name(word), tail @ ..]
                    if ["link", "any-link", "visited"]
                        .iter()
                        .any(|name| word.eq_ignore_ascii_case(name)) =>
                {
                    remaining.attributes =
                        remaining.attributes.checked_sub(1).ok_or(Reject::Limit)?;
                    part.predicates
                        .push(if word.eq_ignore_ascii_case("visited") {
                            Predicate::Visited
                        } else {
                            Predicate::Hyperlink
                        });
                    *tokens = tail;
                    score.1 += 1;
                }
                [Delim(':'), token, tail @ ..] => {
                    let predicate = if let Some(test) = Child::parse(*token) {
                        remaining.children =
                            remaining.children.checked_sub(1).ok_or(Reject::Limit)?;
                        score.1 += 1;
                        Predicate::Child(test)
                    } else if let Function(name, body) = token {
                        alternatives(name, body, score, remaining, scope)?
                    } else {
                        return Err(Reject::Invalid);
                    };
                    part.predicates.push(predicate);
                    *tokens = tail;
                }
                [Delim('.'), Name(class), tail @ ..] => {
                    part.classes.push(class);
                    *tokens = tail;
                    score.1 += 1;
                }
                [Hash(id), tail @ ..] if identifier(id) => {
                    part.ids.push(id);
                    *tokens = tail;
                    score.0 += 1;
                }
                _ => break,
            }
        }
        (before != tokens.len())
            .then_some(part)
            .ok_or(Reject::Invalid)
    }
}

fn alternatives<'a>(
    name: &str,
    body: &'a str,
    score: &mut Specificity,
    remaining: &mut Budget,
    parent: Scope,
) -> Result<Predicate<'a>, Reject> {
    let negate = name.eq_ignore_ascii_case("not");
    let zero = name.eq_ignore_ascii_case("where");
    if !(negate || zero || name.eq_ignore_ascii_case("is")) {
        return Err(Reject::Invalid);
    }
    // Bound recursion and the temporary token buffer before descending.
    // Resource failures propagate even through otherwise forgiving lists.
    if parent.depth >= 4 || body.len() > 2048 {
        return Err(Reject::Limit);
    }
    let scope = Scope {
        depth: parent.depth + 1,
        under_not: parent.under_not || negate,
    };
    let mut arms = Vec::new();
    let mut highest = Specificity::default();
    for arm in tokenize(body).split(|t| *t == Delim(',')) {
        // Charge empty and rejected slots too. Nested lists and later
        // compounds never recover budget from a discarded argument.
        remaining.arguments = remaining.arguments.checked_sub(1).ok_or(Reject::Limit)?;
        let mut tokens = trim(arm);
        let mut weight = Specificity::default();
        match Compound::consume(&mut tokens, &mut weight, remaining, scope) {
            Ok(part) if tokens.is_empty() => {
                highest = highest.max(weight);
                arms.push(part);
            }
            Err(Reject::Limit) => return Err(Reject::Limit),
            // INVARIANT: Dropping a test under negation can turn an
            // unsupported exclusion into a match. Reject it transitively.
            _ if scope.under_not => return Err(Reject::Invalid),
            _ => {}
        }
    }
    // Specificity is fixed at parse time, even when a weaker arm matches.
    if !zero {
        score.0 += highest.0;
        score.1 += highest.1;
        score.2 += highest.2;
    }
    Ok(Predicate::List { arms, negate })
}
