//! Open a table in its line, beside floats or in the block flow.
use super::*;

impl<'a> Contexts<'a> {
    #[inline(never)]
    pub fn table(
        &mut self,
        grid: &'a table::Grid<'a>,
        (wraps, side): (bool, Float),
        pending: &mut Vec<Visit<'a>>,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'a>,
        probe: Option<table::Probe>,
    ) {
        if grid.inline {
            if flow.atomic.probe.is_some() || probe.is_some() {
                atomic::Widths {
                    minimum: grid.nested_width(table::Probe::Min),
                    preferred: grid.nested_width(table::Probe::Max),
                }
                .span(probe, wraps, lines, flow);
                return;
            }
        } else if let Some(intrinsic_probe) = probe {
            lines.finish(flow, None);
            lines.widest = lines
                .widest
                .max(flow.block.x + grid.nested_width(intrinsic_probe));
            return;
        } else if flow.atomic.probe.is_some() {
            lines.finish(flow, None);
            flow.atomic.probe.as_mut().unwrap().table(grid);
            return;
        }
        let (mut width, mut widths) = grid.widths(flow.block.width);
        if grid.inline || side != Float::None {
            let total = width + grid.horizontal(flow.block.width);
            self.atoms.push(atomic::Suspended::table(
                (total, grid.style().clears()),
                self.block_style,
                wraps,
                lines,
                flow,
            ));
            pending.push(Visit::CloseAtomic(side));
        }
        self.suspended
            .push(lines.finish_block(flow, Default::default()));
        lines.marker = None;
        let mut room = floats::Beside::default();
        if !grid.inline && side == Float::None && flow.floats.is_some() {
            room = grid.beside(flow, &mut width, &mut widths);
        }
        if let Some(scope) = group::Scope::begin(flow, grid.style()) {
            pending.push(Visit::Group(scope));
        }
        let share = if grid.inline || side != Float::None {
            0.
        } else {
            self.share()
        };
        let outer = (self.block_style, share);
        self.block_style = grid.open(flow, outer, pending, room, (width, widths));
        lines.enter(self.block_style);
    }
}
