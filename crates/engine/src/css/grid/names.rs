//! Named lines and areas. A name only means something inside the container
//! that defines it, so an item looks its names up there and keeps numbers.
use super::{Choice, Grid, Line, MAX_TRACKS};
use crate::css::{
    flex::wide,
    token::{
        Token::{self, *},
        tokenize,
    },
};
use std::sync::Arc;

/// One edge as written.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::css) enum Written {
    Known(Line),
    /// A name and which of its lines, counted from one.
    Named(Arc<str>, i32),
}

/// First and last line of each named area, columns before rows.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::css) struct Areas(Vec<(Arc<str>, [[i32; 2]; 2])>);

/// Names of lines that a track list defines. Negative ones count from the
/// end, past a repetition whose length depends on the container.
pub(in crate::css) type Lines = Vec<(Arc<str>, i32)>;

pub(super) fn bracketed(token: &Token<'_>) -> Option<Vec<Arc<str>>> {
    let Brackets(body) = token else { return None };
    tokenize(body)
        .iter()
        .filter(|t| **t != Space)
        .map(|t| match t {
            Name(name) => Some((*name).into()),
            _ => None,
        })
        .collect()
}

impl Areas {
    pub fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        let mut found: Vec<(Arc<str>, [[i32; 2]; 2])> = Vec::new();
        let mut width = None;
        let rows = tokens.iter().filter(|t| **t != Space);
        for (row, token) in rows.enumerate() {
            let Quoted(text) = token else { return None };
            let cells: Vec<_> = text.split_ascii_whitespace().collect();
            // Every row has the same number of cells.
            if cells.is_empty()
                || cells.len() > MAX_TRACKS
                || row >= MAX_TRACKS
                || width.replace(cells.len()).is_some_and(|w| w != cells.len())
            {
                return None;
            }
            for (column, name) in cells.into_iter().enumerate() {
                if name.bytes().all(|b| b == b'.') {
                    continue;
                }
                let (column, row) = (column as i32 + 1, row as i32 + 1);
                match found.iter_mut().find(|(n, _)| **n == *name) {
                    Some((_, [columns, rows])) => {
                        columns[0] = columns[0].min(column);
                        columns[1] = columns[1].max(column + 1);
                        rows[1] = rows[1].max(row + 1);
                    }
                    None => found.push((name.into(), [[column, column + 1], [row, row + 1]])),
                }
            }
        }
        width.map(|_| Self(found))
    }

    pub fn choice(tokens: &[Token<'_>]) -> Option<Choice<Option<Arc<Self>>>> {
        if matches!(tokens, [Name(word)] if word.eq_ignore_ascii_case("none")) {
            return Some(Choice::Initial);
        }
        wide(tokens).or_else(|| Some(Choice::Value(Some(Arc::new(Self::parse(tokens)?)))))
    }

    fn edge(&self, name: &str, axis: usize, edge: usize) -> Option<i32> {
        let (_, area) = self.0.iter().find(|(n, _)| **n == *name)?;
        Some(area[axis][edge])
    }
}

impl Written {
    /// The line an item's edge means inside `container`.
    pub fn find(&self, container: &Grid, axis: usize, edge: usize) -> Line {
        let (name, nth) = match self {
            Self::Known(line) => return *line,
            Self::Named(name, nth) => (name, *nth),
        };
        let area = |name: &str, edge| container.areas.as_ref()?.edge(name, axis, edge);
        let suffixes = ["-start", "-end"];
        let sided = || (0..2).find_map(|edge| area(name.strip_suffix(suffixes[edge])?, edge));
        let line = |name: &str| {
            let names = container.template[axis].as_ref()?.names();
            let mut all = names.iter().filter(|(n, _)| **n == *name);
            let at = usize::try_from(nth.unsigned_abs()).ok()?.checked_sub(1)?;
            if nth > 0 {
                all.nth(at)
            } else {
                all.rev().nth(at)
            }
            .map(|(_, line)| *line)
        };
        area(name, edge)
            .or_else(sided)
            .or_else(|| line(&format!("{name}{}", suffixes[edge])))
            .or_else(|| line(name))
            .map_or(Line::Auto, Line::Number)
    }
}
