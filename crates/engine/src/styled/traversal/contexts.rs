use super::*;

// Keep sibling counters and suspended formatting contexts separate.
// Closing a grid cell must not consume a surrounding atomic line.
pub(super) struct Contexts<'a> {
    pub block_style: &'a Computed,
    pub suspended: Vec<lines::Continuation<'a>>,
    pub atoms: Vec<atomic::Suspended<'a>>,
    pub counter: Option<marker::Counter>,
    pub widths: table::Blocks,
    measuring_cell: bool,
}

impl<'a> Contexts<'a> {
    pub fn new(block_style: &'a Computed, probe: Option<table::Probe>) -> Self {
        Self {
            block_style,
            suspended: Vec::new(),
            atoms: Vec::new(),
            counter: None,
            widths: Default::default(),
            measuring_cell: probe.is_some(),
        }
    }

    pub fn table(
        &mut self,
        grid: &'a table::Grid<'a>,
        wraps: bool,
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
        let (width, widths) = grid.widths(flow.block.width);
        if grid.inline {
            let total = width + grid.horizontal(flow.block.width);
            self.atoms.push(atomic::Suspended::table(
                total,
                self.block_style,
                wraps,
                lines,
                flow,
            ));
            pending.push(Visit::CloseAtomic);
        }
        self.suspended
            .push(lines.finish_block(flow, Default::default()));
        self.block_style = grid.open(flow, self.block_style, pending, width, widths);
        lines.block_font = self.block_style.font;
    }

    pub fn resume(
        &mut self,
        action: Visit<'a>,
        pending: &mut Vec<Visit<'a>>,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'a>,
        sizes: &mut atomic::Sizes,
    ) {
        match action {
            Visit::Enter(..) | Visit::Prefix(..) => unreachable!("handled by the node walk"),
            Visit::CloseAtomic => {
                self.block_style = self
                    .atoms
                    .pop()
                    .expect("paired atomic visits")
                    .close(lines, flow, sizes);
            }
            Visit::Boundary(_) | Visit::ResumeSequence => unreachable!("source traversal only"),
            Visit::Captions(captions) => {
                lines.finish(flow, None);
                self.block_style = captions.advance(flow, pending);
                lines.block_font = self.block_style.font;
            }
            Visit::Table(cursor) => {
                lines.finish(flow, None);
                self.block_style = cursor.advance(flow, pending);
                lines.block_font = self.block_style.font;
            }
            Visit::Finish => {
                lines.finish(flow, None);
            }
            Visit::RestoreCounter(saved) => {
                self.counter = saved;
            }
            Visit::RestoreWrap(before, wraps) => {
                lines.restore_wrap(before, wraps);
            }
            Visit::End(edge) => {
                lines.end(edge, flow);
            }
            Visit::Close(start, parent, outer, link) => {
                let resume = self
                    .suspended
                    .pop()
                    .expect("every block suspends its parent");
                lines.finish_block(flow, resume);
                if self.measuring_cell {
                    self.widths.close(&flow.block, lines, self.block_style);
                }
                let child = std::mem::replace(&mut flow.block, parent);
                if let Some(intrinsic) = flow.atomic.probe.as_mut() {
                    sizes.close_block(intrinsic, self.block_style);
                } else {
                    start.close(
                        child,
                        &mut flow.block,
                        self.block_style,
                        &mut flow.scene,
                        link,
                    );
                }
                self.block_style = outer;
                lines.block_font = outer.font;
            }
        }
    }
}
