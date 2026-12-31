//! Pseudo-classes that take a list or a formula.
use super::*;

pub(super) fn functional<'a>(
    name: &str,
    body: &'a str,
    part: &mut Compound<'a>,
    state: &mut State,
    place: Place<'_, 'a>,
) -> Result<(), Miss> {
    if name.starts_with("nth-") {
        let nth = Nth::parse(name, body).ok_or(Miss::Invalid)?;
        part.tests.push(Test::Nth(nth));
        state.weight += CLASS;
        return Ok(());
    }
    let body_tokens = tokenize(body);
    let argument = trim(&body_tokens);
    match name {
        "lang" => {
            let [Name(tag) | Quoted(tag)] = argument else {
                return Err(Miss::Invalid);
            };
            part.tests.push(Test::Language(tag));
            state.weight += CLASS;
            return Ok(());
        }
        "dir" => {
            // The engine lays every line out from left to right.
            let left = matches!(argument, [Name(s)] if s.eq_ignore_ascii_case("ltr"));
            state.never |= !left;
            state.weight += CLASS;
            return Ok(());
        }
        "host" | "host-context" | "state" => {
            state.never = true;
            return Ok(());
        }
        "is" | "where" | "matches" | "-webkit-any" | "not" | "has" => {}
        _ => return Err(Miss::Invalid),
    }
    if place.depth == MAX_DEPTH {
        return Err(Miss::Invalid);
    }
    let inner = Place {
        depth: place.depth + 1,
        // Arms of `:is` resolve on their own, without the nested parent.
        parent: place.parent.filter(|_| body.contains('&')),
        relative: name == "has",
        ..place
    };
    let mut arms = Vec::new();
    // The weight counts arms that this document can never satisfy too, but
    // such an arm is usually the lighter one and cannot be recovered here.
    let mut heaviest_absent = 0;
    for arm in argument.split(|t| *t == Delim(',')) {
        match selector(trim(arm), inner) {
            Ok(selector) if selector.side.is_none() => arms.push(Rc::new(selector)),
            Err(Miss::Absent) => heaviest_absent = heaviest_absent.max(weigh(trim(arm), inner)),
            // Only these two forgive an arm they cannot read. Dropping one
            // under a negation would turn an exclusion into a match.
            _ if matches!(name, "is" | "where" | "matches" | "-webkit-any") => {}
            _ => return Err(Miss::Invalid),
        }
    }
    if name != "where" {
        state.weight += heaviest(&arms).max(heaviest_absent);
    }
    let arms: List<'a> = arms.into();
    match name {
        "not" if arms.is_empty() => {}
        "not" => part.tests.push(Test::Not(arms)),
        _ if arms.is_empty() => state.absent = true,
        "has" => part.tests.push(Test::Has(arms)),
        _ => part.tests.push(Test::Is(arms)),
    }
    Ok(())
}

/// The specificity of a valid arm that names something absent.
pub(super) fn weigh(tokens: &[Token<'_>], place: Place<'_, '_>) -> Specificity {
    tokens
        .iter()
        .zip(tokens.iter().skip(1).map(Some).chain([None]))
        .map(|(token, next)| match (token, next) {
            (Hash(_), _) => ID,
            (Brackets(_), _) | (Delim('.'), _) => CLASS,
            (Delim(':'), Some(Name(_))) => CLASS,
            (Function(name, _), _) if name.eq_ignore_ascii_case("where") => 0,
            (Function(name, body), _) if place.depth < MAX_DEPTH => {
                if name.to_ascii_lowercase().starts_with("nth-") {
                    return CLASS;
                }
                let deeper = Place {
                    depth: place.depth + 1,
                    ..place
                };
                tokenize(body)
                    .split(|t| *t == Delim(','))
                    .map(|arm| weigh(trim(arm), deeper))
                    .max()
                    .unwrap_or(0)
            }
            _ => 0,
        })
        .sum::<Specificity>()
        + names(tokens)
}

/// Element names, which stand first or right after a combinator.
pub(super) fn names(tokens: &[Token<'_>]) -> Specificity {
    let mut start = true;
    let mut count = 0;
    for token in tokens {
        count += NAME * u32::from(start && matches!(token, Name(_)));
        start = matches!(token, Space | Delim('>' | '+' | '~'));
    }
    count
}
