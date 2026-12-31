//! One selector list. An arm whose names the document never uses cannot
//! match and is dropped, but only after its syntax has been accepted.
mod functional;
use super::{
    Attribute, Combinator, Compound, List, Nth, Selector, Specificity, Test,
    pseudo::{self, Part},
    tree::{Kind, Tree},
};
use crate::css::token::{
    Token::{self, *},
    escaped, identifier, tokenize, trim,
};
use functional::functional;
use std::borrow::Cow;
use std::rc::Rc;

const MAX_DEPTH: u8 = 8;
/// One functional argument, before its secondary token buffer is made.
const MAX_BODY: usize = 8192;

const ID: Specificity = 1 << 20;
const CLASS: Specificity = 1 << 10;
const NAME: Specificity = 1;

/// Where an arm is being read.
#[derive(Clone, Copy)]
pub(in crate::css) struct Place<'s, 'a> {
    pub tree: &'s Tree<'s>,
    /// The list that `&` stands for inside a nested rule.
    pub parent: Option<&'s List<'a>>,
    depth: u8,
    relative: bool,
}

impl<'s, 'a> Place<'s, 'a> {
    pub fn new(tree: &'s Tree<'s>, parent: Option<&'s List<'a>>) -> Self {
        Self {
            tree,
            parent,
            depth: 0,
            relative: false,
        }
    }
}

/// Why an arm yields nothing.
enum Miss {
    /// Correct syntax that cannot match anything in this document.
    Absent,
    Invalid,
}

/// The arms that could match, or nothing when any arm is invalid. Keeping
/// the good arms of a bad list would apply rules that browsers discard.
pub(in crate::css) fn list<'a>(
    tokens: &[Token<'a>],
    place: Place<'_, 'a>,
) -> Option<Vec<Selector<'a>>> {
    let mut found = Vec::new();
    for arm in tokens.split(|t| *t == Delim(',')) {
        match selector(trim(arm), place) {
            Ok(selector) => found.push(selector),
            Err(Miss::Absent) => {}
            Err(Miss::Invalid) => return None,
        }
    }
    Some(found)
}

fn combinator(tokens: &mut &[Token<'_>]) -> Option<Combinator> {
    let spaced = matches!(tokens, [Space, ..]);
    let rest = trim(tokens);
    let kind = match rest {
        [Delim('>'), ..] => Combinator::Child,
        [Delim('+'), ..] => Combinator::Next,
        [Delim('~'), ..] => Combinator::Later,
        _ => {
            *tokens = rest;
            return spaced.then_some(Combinator::Descendant);
        }
    };
    *tokens = trim(&rest[1..]);
    Some(kind)
}

fn selector<'a>(mut tokens: &[Token<'a>], place: Place<'_, 'a>) -> Result<Selector<'a>, Miss> {
    let mut chain: Vec<(Compound<'a>, Combinator)> = Vec::new();
    let mut state = State::default();
    let lead = combinator(&mut tokens);
    // A leading combinator needs something for it to start from.
    if lead.is_some() && !place.relative && place.parent.is_none() {
        return Err(Miss::Invalid);
    }
    let lead = lead.unwrap_or(Combinator::Descendant);
    let mut relation = lead;
    loop {
        let compound = compound(&mut tokens, &mut state, place)?;
        chain.push((compound, relation));
        if tokens.is_empty() {
            break;
        }
        // Nothing may follow a pseudo-element except its own states.
        if state.ended {
            return Err(Miss::Invalid);
        }
        relation = combinator(&mut tokens).ok_or(Miss::Invalid)?;
    }
    // A relative arm hangs from its scope. A nested rule without `&` hangs
    // from the parent rule, which adds that rule's own weight.
    if place.relative {
        let scope = Compound {
            tests: vec![Test::Scope],
            ..Compound::default()
        };
        chain.insert(0, (scope, Combinator::Descendant));
    } else if let Some(parent) = place.parent.filter(|_| !state.nested) {
        state.weight += heaviest(parent);
        let outer = Compound {
            tests: vec![Test::Is(parent.clone())],
            ..Compound::default()
        };
        chain.insert(0, (outer, Combinator::Descendant));
    }
    // Written left to right with each relation beside its right-hand side.
    // Matching goes the other way and wants it beside the compound it leaves.
    chain.reverse();
    if state.absent || state.never {
        return Err(Miss::Absent);
    }
    let mut needs = 0;
    for pair in chain.windows(2) {
        if matches!(pair[0].1, Combinator::Descendant | Combinator::Child) {
            needs |= pair[1].0.marks();
        }
    }
    Ok(Selector {
        chain,
        specificity: state.weight,
        side: state.side,
        needs,
        lead,
    })
}

fn heaviest(list: &[Rc<Selector<'_>>]) -> Specificity {
    list.iter().map(|s| s.specificity).max().unwrap_or(0)
}

#[derive(Default)]
struct State {
    weight: Specificity,
    side: Option<super::Side>,
    ended: bool,
    absent: bool,
    never: bool,
    nested: bool,
}

/// An identifier with its escapes decoded.
fn ident<'a>(token: &Token<'a>) -> Option<Cow<'a, str>> {
    match token {
        Name(name) => Some((*name).into()),
        EscapedName(raw) => escaped::decode(raw).map(Into::into),
        _ => None,
    }
}

fn compound<'a>(
    tokens: &mut &[Token<'a>],
    state: &mut State,
    place: Place<'_, 'a>,
) -> Result<Compound<'a>, Miss> {
    let mut part = Compound::default();
    let before = tokens.len();
    let tree = place.tree;
    // Zero means no demand, so a missing name has to be remembered apart.
    let atom = |name: &str, kind, state: &mut State| {
        tree.atom(name, kind).unwrap_or_else(|| {
            state.absent = true;
            0
        })
    };
    if let Some(name) = tokens.first().and_then(ident) {
        part.tag = atom(&name, Kind::Tag, state);
        state.weight += NAME;
        *tokens = &tokens[1..];
    } else if let [Delim('*'), rest @ ..] = tokens {
        *tokens = rest;
    }
    loop {
        match *tokens {
            [Delim('&'), rest @ ..] => {
                let parent = place.parent.ok_or(Miss::Invalid)?;
                state.nested = true;
                state.weight += heaviest(parent);
                part.tests.push(Test::Is(parent.clone()));
                *tokens = rest;
            }
            [Delim('.'), name, rest @ ..] => {
                let name = ident(name).ok_or(Miss::Invalid)?;
                part.classes.push(atom(&name, Kind::Class, state));
                state.weight += CLASS;
                *tokens = rest;
            }
            [Hash(name), rest @ ..] if identifier(name) => {
                let id = atom(name, Kind::Id, state);
                // One element cannot carry two different IDs.
                state.absent |= part.id != 0 && part.id != id;
                part.id = id;
                state.weight += ID;
                *tokens = rest;
            }
            [Brackets(body), rest @ ..] => {
                let test = Attribute::parse(body).ok_or(Miss::Invalid)?;
                part.tests.push(Test::Attribute(test));
                state.weight += CLASS;
                *tokens = rest;
            }
            [Delim(':'), Delim(':'), name, rest @ ..] => {
                element(name, false, state)?;
                *tokens = rest;
            }
            [Delim(':'), name, rest @ ..] => {
                class(name, &mut part, state, place)?;
                *tokens = rest;
            }
            _ => break,
        }
    }
    if before == tokens.len() {
        return Err(Miss::Invalid);
    }
    Ok(part)
}

fn element(token: &Token<'_>, single: bool, state: &mut State) -> Result<(), Miss> {
    let (Name(name) | Function(name, _)) = token else {
        return Err(Miss::Invalid);
    };
    let part = pseudo::part(&name.to_ascii_lowercase(), single);
    state.weight += NAME;
    state.ended = true;
    match part.ok_or(Miss::Invalid)? {
        // A generated box generates none of its own.
        Part::Side(_) if state.side.is_some() => return Err(Miss::Invalid),
        Part::Side(side) => state.side = Some(side),
        Part::Undrawn => state.never = true,
    }
    Ok(())
}

fn class<'a>(
    token: &Token<'a>,
    part: &mut Compound<'a>,
    state: &mut State,
    place: Place<'_, 'a>,
) -> Result<(), Miss> {
    let name = match token {
        Name(name) => name.to_ascii_lowercase(),
        Function(name, body) if body.len() <= MAX_BODY => {
            return functional(&name.to_ascii_lowercase(), body, part, state, place);
        }
        _ => return Err(Miss::Invalid),
    };
    if matches!(
        name.as_str(),
        "before" | "after" | "first-line" | "first-letter"
    ) {
        return element(token, true, state);
    }
    state.weight += CLASS;
    // An only child is both the first and the last.
    if let "only-child" | "only-of-type" = name.as_str() {
        for from_end in [false, true] {
            let nth = Nth::first(from_end, name == "only-of-type");
            part.tests.push(Test::Nth(nth));
        }
        return Ok(());
    }
    match named(&name).ok_or(Miss::Invalid)? {
        // Known, but nothing in a page drawn once is in this state.
        Test::Never => state.never = true,
        test => part.tests.push(test),
    }
    Ok(())
}

fn named<'a>(name: &str) -> Option<Test<'a>> {
    Some(match name {
        "root" => Test::Root,
        "scope" => Test::Scope,
        "empty" => Test::Empty,
        "link" | "any-link" | "-webkit-any-link" => Test::Hyperlink,
        "checked" => Test::Checked,
        "enabled" => Test::Enabled(true),
        "disabled" => Test::Enabled(false),
        "required" => Test::Required(true),
        "optional" => Test::Required(false),
        "placeholder-shown" => Test::Placeholder,
        "read-write" => Test::Editable(true),
        "read-only" => Test::Editable(false),
        "first-child" => Test::Nth(Nth::first(false, false)),
        "last-child" => Test::Nth(Nth::first(true, false)),
        "first-of-type" => Test::Nth(Nth::first(false, true)),
        "last-of-type" => Test::Nth(Nth::first(true, true)),
        // Every element here is defined and holds an acceptable value.
        "defined" | "valid" | "in-range" => Test::Not(List::from([])),
        name if pseudo::never(name) => Test::Never,
        _ => return None,
    })
}
