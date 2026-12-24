//! Inherited table model. Ordinary elements carry no field for it.
use super::{
    Computed, Display,
    declaration::Choice,
    token::{Token, escaped},
    units::Measure,
    visual::Draft,
};

// Saturate far beyond any page, so sums of gaps stay finite and exact.
const MAX_GAP: f64 = 16_777_216.;

/// Horizontal and vertical `border-spacing` in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Separation {
    pub gap: [f64; 2],
}

#[derive(Clone, Copy)]
pub(super) struct Spacing([Measure; 2]);

/// CSS-wide keywords of an inherited property without a UA declaration.
fn wide<T>(tokens: &[Token<'_>]) -> Option<Choice<T>> {
    let [Token::Name(word) | Token::EscapedName(word)] = tokens else {
        return None;
    };
    if escaped::matches(word, "initial") {
        return Some(Choice::Initial);
    }
    ["inherit", "unset", "revert", "revert-layer"]
        .iter()
        .any(|name| escaped::matches(word, name))
        .then_some(Choice::Inherit)
}

impl Spacing {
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
        depth: usize,
        draft: Option<&Draft>,
        output: &Computed,
        parent: &Computed,
        rem: f64,
    ) -> Separation {
        let outer = self.0.last().map_or_else(Separation::default, |e| e.1);
        let mut own = outer;
        if let Some(choice) = draft.and_then(|d| d.spacing) {
            own.gap = choice.resolve([0.; 2], outer.gap, |v| {
                v.0.map(|m| m.pixels(output.font.size, rem).min(MAX_GAP))
            });
        }
        if own != outer {
            self.0.push((depth, own));
        }
        if output.display.is_table_wrapper() {
            own
        } else if output.display.is_table() && !proper(output.display, parent.display) {
            // Repair may wrap this box in an anonymous table, which
            // inherits from the surroundings rather than from the box.
            outer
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
}
