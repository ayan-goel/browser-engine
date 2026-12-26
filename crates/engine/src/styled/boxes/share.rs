//! HTML's box alignment, which text-align in CSS never performs.
use super::*;

impl BoxStart {
    /// Give the container's share of the spare width to the left side, as
    /// two automatic margins would. A box with one of its own keeps it.
    pub fn share_spare(&mut self, child: &mut Block, parent: &Block, style: &Computed, share: f64) {
        if share == 0. || style.positioned() {
            return;
        }
        let (margin, _) = style.block_edges(parent.width);
        let (Some(left), Some(right)) = (margin.left, margin.right) else {
            return;
        };
        let offset = (parent.width - left - self.width - right).max(0.) * share;
        self.left += offset;
        child.x += offset;
    }
}
