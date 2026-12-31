//! Track lists. Repetitions stay compressed, so a short declaration cannot
//! make the cascade allocate every track that it names.
mod tracks;
use super::{
    Choice, MAX_TRACKS,
    names::{Lines, bracketed},
};
use crate::css::{
    Length,
    calc::Sum,
    dimensions::{Axis, length},
    flex::{keyword, wide},
    token::{
        Token::{self, Delim, Expanded, Function, Number, Space},
        escaped, tokenize, trim,
    },
    units::Measure,
    variables,
};
use std::{ops::Range, sync::Arc};
pub(crate) use tracks::Tracks;

// Layout sums tracks and factors. A shared ceiling keeps every sum finite.
const MAX_SIZE: f64 = 16_777_216.;

#[derive(Clone, Debug, PartialEq)]
enum Size {
    Auto,
    MinContent,
    MaxContent,
    Flex(f64),
    Length(Measure),
    // Boxed so that ordinary tracks do not carry four coefficients.
    Calc(Box<Sum>),
    /// The smallest or largest of several lengths.
    Bound(Bound),
}

#[derive(Clone)]
struct Bound(Axis);

// Two lists only have to be equal when they come from the same rule, and
// those share their storage.
impl PartialEq for Bound {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}

impl std::fmt::Debug for Bound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Bound")
    }
}

/// One side of a track with its lengths in used pixels where possible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Breadth {
    Auto,
    MinContent,
    MaxContent,
    Flex(f64),
    Size(Length),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Repeat {
    Count(u16),
    Fill,
    Fit,
}

#[derive(Debug, PartialEq)]
pub(in crate::css) struct List {
    // Written tracks as their minimum and maximum.
    tracks: Vec<[Size; 2]>,
    // Adjacent runs that cover every written track in order.
    runs: Vec<(Range<usize>, Repeat)>,
    names: Lines,
}

fn arguments<'a>(token: Token<'a>) -> Option<(&'a str, Vec<Token<'a>>)> {
    match token {
        Function(name, args) => Some((name, tokenize(args))),
        Expanded(name, args) => Some((name, variables::tokens(args)?)),
        _ => None,
    }
}

impl Size {
    fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        let names = [("auto", 0), ("min-content", 1), ("max-content", 2)];
        if let Some(index) = keyword(tokens, &names) {
            return Some([Self::Auto, Self::MinContent, Self::MaxContent][index].clone());
        }
        match tokens {
            [Number(n, unit)] if unit.eq_ignore_ascii_case("fr") => {
                (*n >= 0.).then(|| Self::Flex(n.min(MAX_SIZE)))
            }
            [token @ (Function(..) | Expanded(..))] => {
                let (name, args) = arguments(*token)?;
                if ["min", "max", "clamp"]
                    .iter()
                    .any(|key| escaped::matches(name, key))
                {
                    return Axis::numeric(tokens).map(|axis| Self::Bound(Bound(axis)));
                }
                escaped::matches(name, "calc").then_some(())?;
                Some(Self::Calc(Box::new(Sum::from_tokens(&args)?)))
            }
            _ => Measure::nonnegative(tokens).map(Self::Length),
        }
    }

    fn track(token: Token<'_>) -> Option<[Self; 2]> {
        if let Some((name, args)) = arguments(token)
            && escaped::matches(name, "minmax")
        {
            let mut parts = args.split(|t| *t == Delim(',')).map(trim);
            let track = [Self::parse(parts.next()?)?, Self::parse(parts.next()?)?];
            // A flexible minimum is invalid, not a synonym for auto.
            return (parts.next().is_none() && !matches!(track[0], Self::Flex(_))).then_some(track);
        }
        // The least of the content and the argument. Growing with the content
        // is what pages use it for.
        if arguments(token).is_some_and(|(name, _)| escaped::matches(name, "fit-content")) {
            return Some([Self::MinContent, Self::MaxContent]);
        }
        let size = Self::parse(&[token])?;
        let minimum = match &size {
            Self::Flex(_) => Self::Auto,
            other => other.clone(),
        };
        Some([minimum, size])
    }

    fn fixed(&self) -> bool {
        matches!(self, Self::Length(_) | Self::Calc(_) | Self::Bound(_))
    }
}

/// Tracks and the names between them.
type Written = (Vec<[Size; 2]>, Lines);

impl List {
    /// Tracks with the names between them. Each name keeps the number of
    /// tracks before it.
    fn sizes(tokens: &[Token<'_>]) -> Option<Written> {
        let (mut tracks, mut names) = (Vec::new(), Lines::new());
        for token in tokens.iter().filter(|t| **t != Space) {
            if let Some(list) = bracketed(token) {
                names.extend(list.into_iter().map(|name| (name, tracks.len() as i32)));
            } else {
                tracks.push(Size::track(*token)?);
            }
        }
        (!tracks.is_empty() && tracks.len() <= MAX_TRACKS && names.len() <= MAX_TRACKS)
            .then_some((tracks, names))
    }

    fn repeat(args: &[Token<'_>]) -> Option<(Repeat, Written)> {
        let comma = args.iter().position(|t| *t == Delim(','))?;
        let count = trim(&args[..comma]);
        let names = [("auto-fill", Repeat::Fill), ("auto-fit", Repeat::Fit)];
        let repeat = match count {
            [Number(n, "")] if n.fract() == 0. && (1.0..=MAX_TRACKS as f64).contains(n) => {
                Repeat::Count(*n as u16)
            }
            _ => keyword(count, &names)?,
        };
        Some((repeat, Self::sizes(&args[comma + 1..])?))
    }

    fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        let mut list = Self {
            tracks: Vec::new(),
            runs: Vec::new(),
            names: Vec::new(),
        };
        let mut total = 0;
        // Tracks before the automatic repetition, once there is one.
        let mut open = None;
        let mut after = Lines::new();
        for &token in tokens.iter().filter(|t| **t != Space) {
            if let Some(names) = bracketed(&token) {
                let target = if open.is_some() {
                    &mut after
                } else {
                    &mut list.names
                };
                target.extend(names.into_iter().map(|name| (name, total as i32)));
                continue;
            }
            let repeated = arguments(token).filter(|(name, _)| escaped::matches(name, "repeat"));
            let (repeat, (tracks, names)) = match repeated {
                Some((_, args)) => Self::repeat(&args)?,
                None => (Repeat::Count(1), (vec![Size::track(token)?], Lines::new())),
            };
            // INVARIANT: Charge the expanded length while the list is still
            // compressed. An automatic repetition fills at least once.
            let count = match repeat {
                Repeat::Count(n) => usize::from(n),
                Repeat::Fill | Repeat::Fit => 1,
            };
            if total + tracks.len() * count > MAX_TRACKS || names.len() * count > MAX_TRACKS {
                return None;
            }
            if open.is_none() {
                for i in 0..count {
                    let before = (total + i * tracks.len()) as i32;
                    let names = names.iter().map(|(n, at)| (n.clone(), before + at));
                    list.names.extend(names);
                }
            }
            total += tracks.len() * count;
            if !matches!(repeat, Repeat::Count(_)) {
                open = Some(total);
            }
            let start = list.tracks.len();
            list.tracks.extend(tracks);
            list.runs.push((start..list.tracks.len(), repeat));
        }
        let automatic = |r: &Repeat| !matches!(r, Repeat::Count(_));
        match list.runs.iter().filter(|(_, r)| automatic(r)).count() {
            0 => {}
            // The number of repetitions must not depend on content.
            1 if list.tracks.iter().all(|t| t.iter().any(Size::fixed)) => {}
            _ => return None,
        }
        // Lines count from one, and from minus one at the end.
        for (_, at) in &mut list.names {
            *at += 1;
        }
        let end = total as i32;
        list.names
            .extend(after.into_iter().map(|(name, at)| (name, at - end - 1)));
        list.names.truncate(MAX_TRACKS);
        (total > 0).then_some(list)
    }

    pub fn template(tokens: &[Token<'_>]) -> Option<Choice<Arc<Self>>> {
        if keyword(tokens, &[("none", ())]).is_some() {
            return Some(Choice::Initial);
        }
        wide(tokens).or_else(|| Self::parse(tokens).map(|v| Choice::Value(Arc::new(v))))
    }

    pub fn implicit(tokens: &[Token<'_>]) -> Option<Choice<Arc<Self>>> {
        if keyword(tokens, &[("auto", ())]).is_some() {
            return Some(Choice::Initial);
        }
        let list = || {
            // Implicit lines have no names of their own.
            let (tracks, _) = Self::sizes(tokens)?;
            let runs = vec![(0..tracks.len(), Repeat::Count(1))];
            Some(Choice::Value(Arc::new(Self {
                tracks,
                runs,
                names: Vec::new(),
            })))
        };
        wide(tokens).or_else(list)
    }
}
