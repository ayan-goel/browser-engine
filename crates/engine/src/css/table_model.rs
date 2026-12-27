//! Keep table properties on the cascade stack, outside ordinary computed boxes.
use super::{
    Computed, Display, Edges, Length,
    declaration::Choice,
    lengths::BoxLengths,
    token::{Token, escaped},
    units::Measure,
    visual::Draft,
};

// Saturate far beyond any page, so sums of gaps stay finite and exact.
const MAX_GAP: f64 = 16_777_216.;

/// Horizontal and vertical `border-spacing` in CSS pixels, and whether
/// `border-collapse` asks for shared borders instead.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Separation {
    pub gap: [f64; 2],
    pub collapse: bool,
    /// `table-layout: fixed`, which does not inherit like the other two.
    pub fixed: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Spacing([Measure; 2]);

/// CSS-wide keywords. The `ua` module handles rollback, since an HTML table
/// has UA values for both properties.
fn wide<T>(tokens: &[Token<'_>]) -> Option<Choice<T>> {
    let [Token::Name(word) | Token::EscapedName(word)] = tokens else {
        return None;
    };
    if escaped::matches(word, "initial") {
        return Some(Choice::Initial);
    }
    ["inherit", "unset"]
        .iter()
        .any(|name| escaped::matches(word, name))
        .then_some(Choice::Inherit)
}

pub(super) fn collapse(tokens: &[Token<'_>]) -> Option<Choice<bool>> {
    if let Some(choice) = wide(tokens) {
        return Some(choice);
    }
    let [Token::Name(word) | Token::EscapedName(word)] = tokens else {
        return None;
    };
    [("collapse", true), ("separate", false)]
        .into_iter()
        .find_map(|(name, value)| escaped::matches(word, name).then_some(Choice::Value(value)))
}

pub(super) fn layout(tokens: &[Token<'_>]) -> Option<Choice<bool>> {
    let [Token::Name(word) | Token::EscapedName(word)] = tokens else {
        return None;
    };
    if escaped::matches(word, "unset") {
        return Some(Choice::Initial);
    }
    if let Some(choice) = wide(tokens) {
        return Some(choice);
    }
    [("fixed", true), ("auto", false)]
        .into_iter()
        .find_map(|(name, value)| escaped::matches(word, name).then_some(Choice::Value(value)))
}

impl Spacing {
    pub fn px(gap: f64) -> Self {
        Self([Measure::Px(gap); 2])
    }

    pub fn parse(tokens: &[Token<'_>]) -> Option<Choice<Self>> {
        if let Some(choice) = wide(tokens) {
            return Some(choice);
        }
        let mut parts = tokens
            .split(|t| *t == Token::Space)
            .filter(|part| !part.is_empty())
            .map(|part| match Measure::nonnegative(part)? {
                Measure::Percent(_) => None,
                value => Some(value),
            });
        let first = parts.next()??;
        let second = match parts.next() {
            Some(value) => value?,
            None => first,
        };
        parts
            .next()
            .is_none()
            .then_some(Choice::Value(Self([first, second])))
    }
}

/// Values in force, by the ancestor depth of the element that changed them.
/// A page without table declarations never allocates here.
#[derive(Default)]
pub(super) struct Inherited(Vec<(usize, Separation)>);

impl Inherited {
    pub fn leave(&mut self, depth: usize) {
        while self.0.last().is_some_and(|entry| entry.0 >= depth) {
            self.0.pop();
        }
    }

    /// Resolve this element and return the value its own table box, or the
    /// anonymous table around it, will use.
    pub fn enter(
        &mut self,
        (depth, name): (usize, &str),
        draft: Option<&Draft>,
        output: &Computed,
        parent: &Computed,
        rem: f64,
    ) -> Separation {
        let outer = self.0.last().map_or_else(Separation::default, |e| e.1);
        let mut own = super::ua::separation(name).unwrap_or(outer);
        if let Some(choice) = draft.and_then(|d| d.spacing) {
            own.gap = choice.resolve([0.; 2], outer.gap, |v| {
                v.0.map(|m| m.pixels(output.font.size, rem).min(MAX_GAP))
            });
        }
        if let Some(choice) = draft.and_then(|d| d.collapse) {
            own.collapse = choice.resolve(false, outer.collapse, |v| v);
        }
        // Only explicit inheritance copies the parent layout, including
        // when the parent has no table box and stores no separation.
        own.fixed = draft
            .and_then(|d| d.fixed)
            .is_some_and(|value| value.resolve(false, outer.fixed, |v| v));
        if own != outer {
            self.0.push((depth, own));
        }
        if output.display.is_table_wrapper() {
            own
        } else if output.display.is_table() && !proper(output.display, parent.display) {
            // Repair may wrap this box in an anonymous table, which
            // inherits from the surroundings rather than from the box.
            Separation {
                fixed: false,
                ..outer
            }
        } else {
            Separation::default()
        }
    }
}

fn proper(child: Display, parent: Display) -> bool {
    use Display::*;
    parent.is_table_wrapper()
        || matches!(
            (child, parent),
            (
                TableRow,
                TableRowGroup | TableHeaderGroup | TableFooterGroup
            ) | (TableCell, TableRow)
                | (TableColumn, TableColumnGroup)
        )
}

impl Computed {
    /// Present on table wrappers, and on internal boxes that can start an
    /// anonymous one. Other elements report the initial value.
    pub(crate) fn separation(&self) -> Separation {
        self.table().unwrap_or_default()
    }

    /// The table box of a collapsed grid. It has no padding or radius, and
    /// its border only reserves the outer halves that the grid paints.
    pub(crate) fn collapsed_frame(&self, border: Edges<f64>) -> Self {
        let mut frame = self.clone();
        frame.border_width = border;
        frame.border_color = 0;
        let align = self.vertical_align();
        let geometry = frame.geometry_mut();
        // Only the edges change. The clone already owns any percentage pair.
        (geometry.lengths, geometry.units, _) = BoxLengths::split(
            self.box_sizing(),
            self.width(),
            self.height(),
            self.margin(),
            Edges::all(Length::Px(0.)),
        );
        geometry.units.set_vertical(align);
        if let Some(effects) = frame.effects_mut() {
            effects.radius = None;
            effects.colors = None;
        }
        frame
    }
}
