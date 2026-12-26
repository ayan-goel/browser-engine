use super::*;

impl Contexts<'_> {
    /// Tracks and flexible rows place their items by rules of their own.
    pub fn share(&self) -> f64 {
        let display = self.block_style.display;
        if display.is_grid() || display.is_flex() {
            return 0.;
        }
        self.block_style.box_share()
    }
}
