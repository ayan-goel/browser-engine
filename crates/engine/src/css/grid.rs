//! Explicit grid values. They hang from the flex extension, which already
//! owns the shared gaps and alignment, so no other element pays for them.
use super::{
    Align, Computed,
    declaration::{Choice, Specified},
    token::Token,
};
use std::sync::Arc;

mod lines;
mod list;
#[cfg(test)]
mod tests;
mod values;
use list::List;
pub(crate) use list::{Breadth, Repeat, Tracks};
pub(crate) use values::{Flow, Grid, Line, MAX_TRACKS};

/// Index zero is the inline axis with its columns, one the block axis.
type Axis = usize;

#[derive(Clone)]
pub(super) enum Property {
    Template(Axis, Choice<Arc<List>>),
    Auto(Axis, Choice<Arc<List>>),
    Flow(Choice<Flow>),
    // A longhand leaves the other edge untouched.
    Lines(Axis, [Option<Choice<Line>>; 2]),
    Items(Choice<Align>),
    Own(Choice<Align>),
}

#[derive(Default)]
pub(super) struct Draft {
    template: [Choice<Arc<List>>; 2],
    auto: [Choice<Arc<List>>; 2],
    flow: Choice<Flow>,
    lines: [[Choice<Line>; 2]; 2],
    items: Choice<Align>,
    own: Choice<Align>,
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
        }
    }

    pub fn apply(&self, style: &mut Specified) {
        // A reset without an earlier value must not allocate storage.
        let flex = style.visual.as_ref().and_then(|v| v.flex.as_ref());
        if flex.is_none_or(|v| v.grid.is_none()) && self.resets() {
            return;
        }
        let draft = style
            .visual
            .get_or_insert_with(Default::default)
            .flex
            .get_or_insert_with(Default::default)
            .grid
            .get_or_insert_with(Default::default);
        match self {
            Self::Template(axis, v) => draft.template[*axis] = v.clone(),
            Self::Auto(axis, v) => draft.auto[*axis] = v.clone(),
            Self::Flow(v) => draft.flow = *v,
            Self::Lines(axis, pair) => {
                for (slot, value) in draft.lines[*axis].iter_mut().zip(pair) {
                    *slot = value.unwrap_or(*slot);
                }
            }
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
                lines[axis][edge] = choice.resolve(Line::Auto, parent.lines[axis][edge], |v| v);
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
        };
        (value != first).then(|| Box::new(value))
    }
}

impl Computed {
    pub(crate) fn grid(&self) -> Option<&Grid> {
        self.flex().grid.as_deref()
    }
}
