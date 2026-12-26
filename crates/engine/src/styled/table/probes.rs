//! Intrinsic widths of block and image descendants of cells.
use super::*;

// Probes retain only the outer width of a definite block. For auto
// widths include both edges around the widest descendant, without
// adding the trailing edge to unrelated siblings.
#[derive(Default)]
pub(in crate::styled) struct Blocks(Vec<(f64, f64)>);

impl Blocks {
    pub fn open(&mut self, flow: &Flow<'_>, style: &Computed, lines: &mut Lines<'_>, phase: Phase) {
        let edge = InlineBox {
            style,
            link: None,
            anchor: None,
            basis: flow.block.width,
        };
        let (width, _) = flow.block.dimensions(style, phase);
        let x = flow.block.x + edge.left();
        self.0.push((lines.widest, edge.right()));
        lines.widest = x + width.unwrap_or_default();
    }

    pub fn close(&mut self, block: &Block, lines: &mut Lines<'_>, style: &Computed) {
        let (previous, right) = self.0.pop().expect("every measured block was opened");
        let width = match style.width() {
            Length::Px(_) => block.x + block.width,
            _ => lines.widest,
        };
        let limits = style.width_range(None);
        let width = width.min(block.x + limits.max).max(block.x + limits.min);
        lines.widest = previous.max(width + right);
    }
}

pub(in crate::styled) fn image_width(
    flow: &Flow<'_>,
    style: &Computed,
    attributes: &std::collections::BTreeMap<String, String>,
    image: Option<Graphic>,
    probe: Probe,
) -> f64 {
    let edge = InlineBox {
        style,
        link: None,
        anchor: None,
        basis: flow.block.width,
    };
    let phase = Phase::new(flow, Some(probe));
    let width = picture::width(style, attributes, image, &flow.block, phase, flow.measure);
    flow.block.x + width + edge.left() + edge.right()
}
