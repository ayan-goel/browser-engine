use super::*;

// Keep sibling counters and suspended formatting contexts separate.
// Closing a grid cell must not consume a surrounding atomic line.
pub(super) struct Contexts<'a> {
    pub block_style: &'a Computed,
    pub suspended: Vec<lines::Continuation<'a>>,
    pub atoms: Vec<atomic::Suspended<'a>>,
    pub counter: Option<marker::Counter>,
    pub widths: table::Blocks,
    pub grids: Vec<grid::Rows<'a>>,
    pub ports: Vec<overflow::Port>,
    pub offsets: Option<&'a HashMap<NodeId, ScrollOffset>>,
    pub sticky: sticky::Collector,
    // Used limits of the latest opened box. A row or grid reads them
    // before any child opens, while its containing block is known.
    pub heights: crate::css::Bounds,
    /// Set while a table measures one of its cells.
    pub probe: Option<table::Probe>,
}

impl<'a> Contexts<'a> {
    pub fn new(
        block_style: &'a Computed,
        probe: Option<table::Probe>,
        offsets: Option<&'a HashMap<NodeId, ScrollOffset>>,
    ) -> Self {
        Self {
            block_style,
            suspended: Vec::new(),
            atoms: Vec::new(),
            counter: None,
            widths: Default::default(),
            grids: Vec::new(),
            ports: Vec::new(),
            offsets,
            sticky: Default::default(),
            heights: Default::default(),
            probe,
        }
    }

    pub fn begin_item(
        &mut self,
        pending: &mut Vec<Visit<'a>>,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'a>,
    ) {
        // A table directly inside explicit tracks also reports the grid as
        // its block. Its cursor owns the slot, so no streamed row may open.
        let placed = matches!(pending.last(), Some(Visit::Tracks(_)));
        let streamed = self.block_style.display.is_grid() && !placed;
        if streamed && self.probe.is_none() && flow.atomic.probe.is_none() {
            lines.finish(flow, None);
            self.grids
                .last_mut()
                .expect("open grid")
                .collect(flow, true);
            pending.push(Visit::GridRow);
        }
    }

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
        let (width, widths) = grid.widths(flow.block.width);
        if grid.inline || side != Float::None {
            let total = width + grid.horizontal(flow.block.width);
            self.atoms.push(atomic::Suspended::table(
                total,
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
        flow.contain_floats();
        if let Some(scope) = group::Scope::begin(flow, grid.style()) {
            pending.push(Visit::Group(scope));
        }
        let share = if grid.inline || side != Float::None {
            0.
        } else {
            self.share()
        };
        let outer = (self.block_style, share);
        self.block_style = grid.open(flow, outer, pending, width, widths);
        lines.enter(self.block_style);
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
            Visit::Enter(..) | Visit::Positioned(..) | Visit::Prefix(..) => {
                unreachable!("handled by the node walk")
            }
            Visit::CloseAtomic(side) => {
                self.block_style = self
                    .atoms
                    .pop()
                    .expect("paired atomic visits")
                    .close(lines, flow, sizes, side);
            }
            Visit::Boundary(_) | Visit::ResumeSequence => unreachable!("source traversal only"),
            Visit::Captions(captions) => {
                lines.finish(flow, None);
                flow.contain_floats();
                self.block_style = captions.advance(flow, pending);
                lines.enter(self.block_style);
            }
            Visit::Flex(cursor) => {
                self.block_style = cursor.advance(flow, lines, pending, sizes, &mut self.grids);
                lines.enter(self.block_style);
            }
            Visit::Tracks(cursor) => {
                self.block_style = cursor.advance(flow, lines, pending, sizes, &mut self.grids);
                lines.enter(self.block_style);
            }
            Visit::Table(cursor) => {
                lines.finish(flow, None);
                flow.contain_floats();
                self.block_style = cursor.advance(flow, pending);
                lines.enter(self.block_style);
            }
            Visit::GridRow => self
                .grids
                .last_mut()
                .expect("open grid")
                .collect(flow, false),
            Visit::MeasureBox(id) => {
                // Capture the content contribution before block close
                // substitutes any definite outer width.
                lines.finish(flow, None);
                let probe = flow.atomic.probe.as_ref().expect("intrinsic pass");
                sizes.boxes.insert(id, probe.widths);
            }
            Visit::GridEnd => {
                lines.finish(flow, None);
                self.grids
                    .pop()
                    .expect("paired grid visits")
                    .close(flow, self.block_style.display.is_atomic());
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
            Visit::Transform(scope) => scope.finish(flow),
            Visit::Group(scope) => scope.finish(flow),
            Visit::Close(start, parent, outer, link) => {
                let resume = self
                    .suspended
                    .pop()
                    .expect("every block suspends its parent");
                lines.finish_block(flow, resume);
                // A box without a line leaves its marker at the content top.
                lines.marker = lines.marker.and_then(|m| m.before(start.first));
                if self.probe.is_some() {
                    self.widths.close(&flow.block, lines, self.block_style);
                }
                let clipping = self
                    .ports
                    .last()
                    .is_some_and(|port| port.closing(self.suspended.len()));
                if clipping
                    || self.block_style.positioned()
                    || self.block_style.display.independent()
                    || matches!(pending.last(), Some(Visit::GridRow))
                {
                    flow.contain_floats();
                }
                let child = std::mem::replace(&mut flow.block, parent);
                if let Some(intrinsic) = flow.atomic.probe.as_mut() {
                    sizes.close_block(intrinsic, self.block_style);
                } else if matches!(pending.last(), Some(Visit::GridRow)) {
                    let rect = start
                        .finish(child, &mut flow.block, self.block_style, &mut flow.scene)
                        .expect("grid items own independent boxes");
                    self.grids.last_mut().expect("open grid").item(
                        rect,
                        self.block_style,
                        link,
                        flow.block.width,
                    );
                } else {
                    if clipping {
                        self.ports.pop().unwrap().close(
                            &start,
                            child,
                            flow,
                            self.block_style,
                            link,
                        );
                    } else {
                        start.close(
                            child,
                            &mut flow.block,
                            self.block_style,
                            &mut flow.scene,
                            link,
                        );
                    }
                    self.sticky
                        .close(self.suspended.len(), &start, self.block_style, flow);
                }
                self.block_style = outer;
                lines.leave(outer);
            }
        }
    }
}
