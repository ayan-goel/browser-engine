use super::*;

// A caption is an independent block inside the wrapper but outside
// the grid's padding and border. Keep the latter suspended until the
// last caption has established the grid's vertical position.
pub(in crate::styled) struct Captions<'a> {
    grid: &'a Grid<'a>,
    widths: Vec<f64>,
    outer: &'a Computed,
    parent: Block,
    start: BoxStart,
    child: Block,
    next: usize,
    active: Option<(BoxStart, Block, Owner<'a>)>,
}

impl<'a> Grid<'a> {
    pub fn open(
        &'a self,
        flow: &mut Flow<'_>,
        (outer, share): (&'a Computed, f64),
        pending: &mut Vec<Visit<'a>>,
        room: floats::Beside,
        (width, widths): (f64, Vec<f64>),
    ) -> &'a Computed {
        let owner = self.frame();
        let basis = flow.block.width;
        let (mut start, mut child) = BoxStart::open(
            &mut flow.block,
            owner.style,
            &flow.scene,
            (Some(width), None),
            boxes::Ahead::Separate,
        );
        start.pass(&mut child, &flow.block, owner.style, &room);
        if !room.narrows() {
            start.share_spare(&mut child, &flow.block, owner.style, share);
        }
        if room.outer.is_some() {
            pending.push(Visit::Floats(room.outer));
        }
        if self.captions.is_empty() {
            let parent = std::mem::replace(&mut flow.block, child);
            pending.push(Visit::Close(start, parent, outer, owner.link));
            owner.locate(flow);
            self.rows(flow, pending, widths, basis);
        } else {
            let inset = owner.inset(basis);
            let mut wrapper = Block::viewport(width + inset.left + inset.right);
            wrapper.x = start.left;
            wrapper.y = start.y;
            let parent = std::mem::replace(&mut flow.block, wrapper);
            owner.locate(flow);
            pending.push(Visit::Captions(Box::new(Captions {
                grid: self,
                widths,
                outer,
                parent,
                start,
                child,
                next: 0,
                active: None,
            })));
        }
        owner.style
    }
}

impl<'a> Captions<'a> {
    pub fn advance(
        mut self: Box<Self>,
        flow: &mut Flow<'_>,
        pending: &mut Vec<Visit<'a>>,
    ) -> &'a Computed {
        if let Some((start, wrapper, owner)) = self.active.take() {
            let child = std::mem::replace(&mut flow.block, wrapper);
            start.close(
                child,
                &mut flow.block,
                owner.style,
                &mut flow.scene,
                owner.link,
            );
        }
        if let Some(caption) = self.grid.captions.get(self.next) {
            let owner = caption
                .owner
                .expect("captions always have an explicit style");
            let dimensions = flow.block.dimensions(owner.style, Phase::Place);
            let (start, child) = BoxStart::open(
                &mut flow.block,
                owner.style,
                &flow.scene,
                dimensions,
                boxes::Ahead::Separate,
            );
            let wrapper = std::mem::replace(&mut flow.block, child);
            owner.locate(flow);
            self.active = Some((start, wrapper, owner));
            self.next += 1;
            pending.push(Visit::Captions(self));
            caption.schedule(pending);
            return owner.style;
        }
        let owner = self.grid.frame();
        self.start
            .after_captions(&mut self.child, flow.block.next_y(), flow.scene.items.len());
        flow.block = self.child;
        let basis = self.parent.width;
        pending.push(Visit::Close(
            self.start,
            self.parent,
            self.outer,
            owner.link,
        ));
        self.grid.rows(flow, pending, self.widths, basis);
        owner.style
    }
}
