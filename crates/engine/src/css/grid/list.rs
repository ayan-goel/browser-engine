//! Track lists. Repetitions stay compressed, so a short declaration cannot
//! make the cascade allocate every track that it names.
use super::{Choice, MAX_TRACKS};
use crate::css::{
    Length,
    calc::Sum,
    dimensions::length,
    flex::{keyword, wide},
    token::{
        Token::{self, Delim, Expanded, Function, Number, Space},
        escaped, tokenize, trim,
    },
    units::Measure,
    variables,
};
use std::{ops::Range, sync::Arc};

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
        let size = Self::parse(&[token])?;
        let minimum = match &size {
            Self::Flex(_) => Self::Auto,
            other => other.clone(),
        };
        Some([minimum, size])
    }

    fn fixed(&self) -> bool {
        matches!(self, Self::Length(_) | Self::Calc(_))
    }
}

impl List {
    fn sizes(tokens: &[Token<'_>]) -> Option<Vec<[Size; 2]>> {
        let tokens = tokens.iter().filter(|t| **t != Space);
        let tracks: Vec<_> = tokens.map(|t| Size::track(*t)).collect::<Option<_>>()?;
        (!tracks.is_empty() && tracks.len() <= MAX_TRACKS).then_some(tracks)
    }

    fn repeat(args: &[Token<'_>]) -> Option<(Repeat, Vec<[Size; 2]>)> {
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
        };
        let mut total = 0;
        for &token in tokens.iter().filter(|t| **t != Space) {
            let repeated = arguments(token).filter(|(name, _)| escaped::matches(name, "repeat"));
            let (repeat, tracks) = match repeated {
                Some((_, args)) => Self::repeat(&args)?,
                None => (Repeat::Count(1), vec![Size::track(token)?]),
            };
            // INVARIANT: Charge the expanded length while the list is still
            // compressed. An automatic repetition fills at least once.
            let count = match repeat {
                Repeat::Count(n) => usize::from(n),
                Repeat::Fill | Repeat::Fit => 1,
            };
            total += tracks.len() * count;
            if total > MAX_TRACKS {
                return None;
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
            let tracks = Self::sizes(tokens)?;
            let runs = vec![(0..tracks.len(), Repeat::Count(1))];
            Some(Choice::Value(Arc::new(Self { tracks, runs })))
        };
        wide(tokens).or_else(list)
    }
}

/// A shared list with the font sizes of the element that declared it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tracks {
    list: Arc<List>,
    em: f64,
    rem: f64,
}

impl Tracks {
    pub(super) fn new(list: Arc<List>, em: f64, rem: f64) -> Self {
        Self { list, em, rem }
    }

    pub fn runs(&self) -> &[(Range<usize>, Repeat)] {
        &self.list.runs
    }

    pub fn len(&self) -> usize {
        self.list.tracks.len()
    }

    /// The minimum and maximum of one written track.
    pub fn track(&self, index: usize) -> [Breadth; 2] {
        let size = |v: &Size| {
            Breadth::Size(match v {
                Size::Auto => return Breadth::Auto,
                Size::MinContent => return Breadth::MinContent,
                Size::MaxContent => return Breadth::MaxContent,
                Size::Flex(n) => return Breadth::Flex(*n),
                Size::Length(m) => length(*m, self.em, self.rem),
                Size::Calc(sum) => sum.resolve(self.em, self.rem, true),
            })
        };
        let [min, max] = &self.list.tracks[index];
        [size(min), size(max)]
    }
}

impl Breadth {
    /// The definite size, bounded so that sums of tracks stay finite.
    pub fn pixels(self, basis: Option<f64>) -> Option<f64> {
        match self {
            Self::Size(length) => Some(length.pixels(basis)?.clamp(0., MAX_SIZE)),
            _ => None,
        }
    }
}
