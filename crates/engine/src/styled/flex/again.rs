//! Format an item a second time once its final height is known. A line or
//! row can only be measured from automatic heights, but a card inside it
//! still has to spread its own children over the height it is given.
use super::*;

// INVARIANT: second passes nest this deep and a layout makes this many
// inside others. Each level can repeat all of its contents, so without both
// bounds nested boxes would multiply their cost. Page shells nest about four
// deep. Past a bound, only the box itself stretches.
const DEPTH: u8 = 6;
const NESTED: u16 = 256;

/// Second passes that are open, and those that were made inside others.
#[derive(Default)]
pub(in crate::styled) struct Passes {
    pub(super) open: u8,
    nested: u16,
}

// Rounding alone must never repeat a pass.
const CLOSE: f64 = 0.01;

/// One finished layer that needs another pass.
pub(in crate::styled) struct Again {
    pub layer: usize,
    pub item: usize,
    pub height: f64,
}

/// Whether the contents depend on the height of their box.
pub(super) fn fluid(entry: &Entry<'_>, style: &Computed, input: &Input<'_>) -> bool {
    let flexible = style.display.is_flex() || style.display.is_grid();
    flexible
        || input.doc.get(entry.id).is_some_and(|node| {
            let mut children = node.children.iter().filter_map(|id| input.styles.get(id));
            children.any(|child| matches!(child.height(), Length::Percent(_) | Length::Calc { .. }))
        })
}

impl ItemBox<'_> {
    /// Whether stretching this item would move its contents.
    pub(super) fn follows(&self) -> bool {
        self.fluid && self.height.is_none()
    }

    /// The pass this item needs after its first one at `layer`.
    pub fn again(&self, item: usize, layer: (usize, &Layer), height: f64) -> Option<Again> {
        let differs = (height - layer.1.height).abs() > CLOSE;
        (self.follows() && differs).then_some(Again {
            layer: layer.0,
            item,
            height,
        })
    }
}

impl Cursor<'_> {
    /// The next item to repeat after all have been formatted.
    pub(super) fn again(&mut self, block: &Block, passes: &mut Passes) -> Option<Again> {
        let mut aside = self.aside.take()?;
        let next = aside.repeat(passes, |layers| {
            if !self.parent.inherited.flex().direction.vertical() {
                return self.short(layers, block);
            }
            self.length = Some(self.finish_heights(layers, block));
            let turns = (0..self.items.len()).map(|turn| (turn, self.turns.item(turn)));
            turns
                .filter_map(|(turn, index)| {
                    let item = &self.items[index];
                    // CSS Flexbox 1 §9.8. A limit alone gives percentages
                    // no basis, though it still spreads flexible contents.
                    let flexible =
                        |e: InlineBox<'_>| e.style.display.is_flex() || e.style.display.is_grid();
                    if block.height.is_none() && !item.edge.is_some_and(flexible) {
                        return None;
                    }
                    item.again(index, (turn, &layers[turn]), item.main.used)
                })
                .collect()
        });
        self.aside = Some(aside);
        next
    }
}

impl align::Aside {
    /// The next item to repeat. `find` runs once, since a second pass takes
    /// exactly the height it was given and so changes no other item.
    pub fn repeat(
        &mut self,
        passes: &mut Passes,
        find: impl FnOnce(&[Layer]) -> Vec<Again>,
    ) -> Option<Again> {
        if self.again.is_none() {
            let mut found = find(&self.layers);
            if passes.open >= DEPTH || passes.nested >= NESTED {
                found.clear();
            }
            self.again = Some(found);
        }
        let next = self.again.as_mut().and_then(Vec::pop)?;
        self.target = Some(next.layer);
        passes.nested += u16::from(passes.open > 0);
        passes.open += 1;
        Some(next)
    }
}
