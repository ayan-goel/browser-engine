//! Explicit grid values. They hang from the flex extension, which already
//! owns the shared gaps and alignment, so no other element pays for them.
use super::{
    Align, Computed,
    declaration::{Choice, Specified},
    token::{Token, trim},
};
use std::sync::Arc;

mod lines;
mod list;
mod names;
#[cfg(test)]
mod tests;
mod values;
use list::List;
pub(crate) use list::{Breadth, Repeat, Tracks};
use names::{Areas, Written};
pub(crate) use values::{Flow, Grid, Line, MAX_TRACKS};

/// Index zero is the inline axis with its columns, one the block axis.
type Axis = usize;

#[derive(Clone)]
pub(super) enum Property {
    Template(Axis, Choice<Arc<List>>),
    Auto(Axis, Choice<Arc<List>>),
    Flow(Choice<Flow>),
    // A longhand leaves the other edge untouched.
    Lines(Axis, [Option<Choice<Written>>; 2]),
    /// All four edges, rows before columns as the shorthand lists them.
    Area([Choice<Written>; 4]),
    Areas(Choice<Option<Arc<Areas>>>),
    /// Rows, columns and areas at once.
    Whole([Choice<Arc<List>>; 2], Choice<Option<Arc<Areas>>>),
    Items(Choice<Align>),
    Own(Choice<Align>),
    /// Both axes of the items or of one item, the block axis first.
    Place(bool, Choice<Align>, Choice<Align>),
}

#[derive(Default)]
pub(super) struct Draft {
    template: [Choice<Arc<List>>; 2],
    auto: [Choice<Arc<List>>; 2],
    flow: Choice<Flow>,
    lines: [[Choice<Written>; 2]; 2],
    areas: Choice<Option<Arc<Areas>>>,
    items: Choice<Align>,
    own: Choice<Align>,
}

/// The two halves of a pair, or the same value twice.
fn halves<'t, 'a>(tokens: &'t [Token<'a>]) -> (&'t [Token<'a>], &'t [Token<'a>]) {
    match tokens.iter().position(|t| *t == Token::Space) {
        // The one value that itself has two words.
        Some(at)
            if !matches!(tokens[0], Token::Name(w) if ["first", "last", "safe", "unsafe"]
            .iter().any(|k| w.eq_ignore_ascii_case(k))) =>
        {
            (&tokens[..at], &tokens[at + 1..])
        }
        _ => (tokens, tokens),
    }
}

type Whole = ([Choice<Arc<List>>; 2], Choice<Option<Arc<Areas>>>);

/// `rows / columns`, with an optional name table in place of the rows.
fn shorthand(tokens: &[Token<'_>]) -> Option<Whole> {
    if let Some(value) = super::flex::wide(tokens) {
        let areas = match value {
            Choice::Inherit => Choice::Inherit,
            _ => Choice::Initial,
        };
        return Some(([value.clone(), value], areas));
    }
    let mut parts = tokens.split(|t| *t == Token::Delim('/')).map(trim);
    let rows = parts.next()?;
    let columns = parts.next().map_or(Some(Choice::Initial), List::template)?;
    if parts.next().is_some() {
        return None;
    }
    if !rows.iter().any(|t| matches!(t, Token::Quoted(_))) {
        let auto =
            matches!(rows.first(), Some(Token::Name(w)) if w.eq_ignore_ascii_case("auto-flow"));
        let rows = if auto {
            Choice::Initial
        } else {
            List::template(rows)?
        };
        return Some(([columns, rows], Choice::Initial));
    }
    let names: Vec<_> = rows
        .iter()
        .filter(|t| matches!(t, Token::Quoted(_)))
        .copied()
        .collect();
    // A row without a size of its own is automatic.
    let mut sizes = Vec::new();
    let mut open = false;
    for token in rows.iter().filter(|t| **t != Token::Space) {
        match token {
            Token::Quoted(_) => {
                if std::mem::replace(&mut open, true) {
                    sizes.push(Token::Name("auto"));
                }
            }
            Token::Brackets(_) => sizes.push(*token),
            size => {
                open = false;
                sizes.push(*size);
            }
        }
    }
    if open {
        sizes.push(Token::Name("auto"));
    }
    let areas = Choice::Value(Some(Arc::new(Areas::parse(&names)?)));
    Some(([columns, List::template(&sizes)?], areas))
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        let axis = usize::from(name.starts_with("grid-row") || name.ends_with("-rows"));
        Some(match name {
            "grid-template-columns" | "grid-template-rows" => {
                Self::Template(axis, List::template(tokens)?)
            }
            "grid-auto-columns" | "grid-auto-rows" => Self::Auto(axis, List::implicit(tokens)?),
            "grid-auto-flow" => Self::Flow(Flow::parse(tokens)?),
            "grid-column" | "grid-row" => Self::Lines(axis, lines::pair(tokens)?),
            "grid-column-start" | "grid-row-start" => {
                Self::Lines(axis, [Some(lines::single(tokens)?), None])
            }
            "grid-column-end" | "grid-row-end" => {
                Self::Lines(axis, [None, Some(lines::single(tokens)?)])
            }
            "grid-area" => Self::Area(lines::area(tokens)?),
            "grid-template-areas" => Self::Areas(Areas::choice(tokens)?),
            "grid-template" | "grid" => {
                let (lists, areas) = shorthand(tokens)?;
                Self::Whole(lists, areas)
            }
            "place-items" | "place-self" => {
                let (first, second) = halves(tokens);
                let own = name == "place-self";
                let align = lines::justify(first, own)?;
                Self::Place(own, align, lines::justify(second, own)?)
            }
            "justify-items" => Self::Items(lines::justify(tokens, false)?),
            "justify-self" => Self::Own(lines::justify(tokens, true)?),
            _ => return None,
        })
    }

    fn resets(&self) -> bool {
        match self {
            Self::Template(_, v) | Self::Auto(_, v) => matches!(v, Choice::Initial),
            Self::Flow(v) => matches!(v, Choice::Initial),
            Self::Lines(_, pair) => pair.iter().flatten().all(|v| matches!(v, Choice::Initial)),
            Self::Items(v) | Self::Own(v) => matches!(v, Choice::Initial),
            // Rare enough that a needless allocation does not matter.
            Self::Area(_) | Self::Areas(_) | Self::Whole(..) | Self::Place(..) => false,
        }
    }

    pub fn apply(&self, style: &mut Specified) {
        // A reset without an earlier value must not allocate storage.
        let flex = style.visual.as_ref().and_then(|v| v.flex.as_ref());
        if flex.is_none_or(|v| v.grid.is_none()) && self.resets() {
            return;
        }
        let flex = style
            .visual
            .get_or_insert_with(Default::default)
            .flex
            .get_or_insert_with(Default::default);
        if let Self::Place(own, align, _) = self {
            flex.align(*own, *align);
        }
        let draft = flex.grid.get_or_insert_with(Default::default);
        match self {
            Self::Template(axis, v) => draft.template[*axis] = v.clone(),
            Self::Auto(axis, v) => draft.auto[*axis] = v.clone(),
            Self::Flow(v) => draft.flow = *v,
            Self::Lines(axis, pair) => {
                for (slot, value) in draft.lines[*axis].iter_mut().zip(pair) {
                    if let Some(value) = value {
                        *slot = value.clone();
                    }
                }
            }
            Self::Area([top, left, bottom, right]) => {
                draft.lines = [[left.clone(), right.clone()], [top.clone(), bottom.clone()]];
            }
            Self::Areas(v) => draft.areas = v.clone(),
            Self::Whole(lists, areas) => {
                draft.template = lists.clone();
                draft.areas = areas.clone();
                draft.auto = Default::default();
                draft.flow = Choice::Initial;
            }
            Self::Place(false, _, justify) => draft.items = *justify,
            Self::Place(true, _, justify) => draft.own = *justify,
            Self::Items(v) => draft.items = *v,
            Self::Own(v) => draft.own = *v,
        }
    }
}

impl Draft {
    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Option<Box<Grid>> {
        let first = Grid::default();
        let parent = parent.grid().unwrap_or(&first);
        // The list stays shared by every element that a rule matches. Only
        // the font sizes for its relative lengths belong to the element.
        let tracks = |choice: Choice<Arc<List>>, inherited: &Option<Tracks>| {
            choice.resolve(None, inherited.clone(), |list| {
                Some(Tracks::new(list, output.font.size, rem))
            })
        };
        let [columns, rows] = self.template;
        let [auto_columns, auto_rows] = self.auto;
        let mut lines = first.lines;
        for (axis, pair) in self.lines.into_iter().enumerate() {
            for (edge, choice) in pair.into_iter().enumerate() {
                lines[axis][edge] = choice.resolve(Line::Auto, parent.lines[axis][edge], |v| {
                    v.find(parent, axis, edge)
                });
            }
        }
        let value = Grid {
            template: [
                tracks(columns, &parent.template[0]),
                tracks(rows, &parent.template[1]),
            ],
            auto: [
                tracks(auto_columns, &parent.auto[0]),
                tracks(auto_rows, &parent.auto[1]),
            ],
            flow: self.flow.resolve(first.flow, parent.flow, |v| v),
            lines,
            items: self.items.resolve(first.items, parent.items, |v| v),
            own: self.own.resolve(first.own, parent.own, |v| v),
            areas: self.areas.resolve(None, parent.areas.clone(), |v| v),
        };
        (value != first).then(|| Box::new(value))
    }
}

impl Computed {
    /// An element without a box stands between a container and its items.
    /// Hand the container's names on, or the items could not find them.
    pub(super) fn pass_names(&mut self, container: &Self) {
        let Some(grid) = container
            .grid()
            .filter(|g| g.areas.is_some() || g.template.iter().any(Option::is_some))
        else {
            return;
        };
        let grid = Some(Box::new(Grid {
            template: grid.template.clone(),
            areas: grid.areas.clone(),
            ..Grid::default()
        }));
        let mut flex = self.flex().clone();
        flex.grid = grid;
        let first = super::visual::Effects {
            flex: Some(Box::new(flex.clone())),
            ..Default::default()
        };
        self.extend(first).flex = Some(Box::new(flex));
    }

    pub(crate) fn grid(&self) -> Option<&Grid> {
        self.flex().grid.as_deref()
    }
}
