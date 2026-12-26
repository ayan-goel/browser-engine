use super::*;

impl Grid<'_> {
    /// Find room beside floats. Columns without a declared total narrow
    /// down to their minimum before the table moves below a float.
    #[inline(never)]
    pub fn beside(
        &self,
        flow: &mut Flow<'_>,
        width: &mut f64,
        widths: &mut Vec<f64>,
    ) -> floats::Beside {
        let style = self.frame().style;
        let basis = flow.block.width;
        let flexible = style.content_width(Some(basis)).is_none();
        let outside = self.horizontal(basis);
        let edges = style.margin();
        let margin = |side| boxes::px(side, basis).unwrap_or_default();
        let margins = margin(edges.left) + margin(edges.right);
        let sized = |space: f64| {
            if flexible {
                self.widths(space + margins)
            } else {
                self.widths(basis)
            }
        };
        let need = floats::Need {
            margins: boxes::Ahead::Separate.with(style, basis),
            height: None,
            fits: &|space| sized(space).0 + outside - margins <= space,
        };
        let room = flow.beside(style, need);
        if room.narrows() {
            (*width, *widths) = sized(basis - margins - room.left - room.right);
        }
        room
    }
}
