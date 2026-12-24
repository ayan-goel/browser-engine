//! One implicit column. Blockified boxes separate contiguous text in
//! the normal line builder, so boxless wrappers need no second walk.
use super::*;
use crate::css::Bounds;
use std::mem;

pub(super) fn fits_content(style: &Computed) -> bool {
    let m = style.margin();
    style.width() == Length::Auto && (m.left == Length::Auto || m.right == Length::Auto)
}

pub(super) fn fit(id: NodeId, style: &Computed, track: &Block, sizes: &atomic::Sizes) -> f64 {
    // Auto margins absorb spare space instead of stretching the box.
    let edge = InlineBox {
        style,
        basis: track.width,
        link: None,
        anchor: None,
    };
    let content = sizes.boxes[&id].fit(track.width - edge.left() - edge.right());
    style.width_range(Some(track.width)).fit(content)
}

struct ItemBox<'a> {
    rect: Rect,
    style: &'a Computed,
    link: Option<usize>,
    // Largest border box that stretching may produce.
    ceiling: f64,
}

struct Row<'a> {
    scene: Scene,
    first: Option<f64>,
    height: f64,
    item: Option<ItemBox<'a>>,
}

pub(super) struct Rows<'a> {
    container: Block,
    heights: Bounds,
    origin_y: f64,
    // Used space between rows, never before the first or after the last.
    gap: f64,
    placed: bool,
    scene: Scene,
    rows: Vec<Row<'a>>,
    item: Option<ItemBox<'a>>,
    baseline: Option<f64>,
    first: Option<f64>,
    last: Option<f64>,
}

impl<'a> Rows<'a> {
    // A flex item receives its block directly from the row cursor.
    // Both entry paths need a matching grid exit below all child visits.
    pub fn begin(
        stack: &mut Vec<Self>,
        (id, style): (NodeId, &Computed),
        pending: &mut Vec<Visit<'a>>,
        flow: &mut Flow<'a>,
        sizes: &atomic::Sizes,
        heights: Bounds,
    ) {
        if flow.atomic.probe.is_none() {
            let gap = style.flex().row_gap(flow.block.height);
            stack.push(Self::open(flow, sizes.boxes[&id].minimum, gap, heights));
            pending.push(Visit::GridEnd);
        }
    }

    fn open(flow: &mut Flow<'_>, minimum: f64, gap: f64, heights: Bounds) -> Self {
        // The track may overflow a definite container. Keep the original
        // content box for the container's own paint and following siblings.
        let mut track = Block::viewport(flow.block.width.max(minimum));
        track.line_height = flow.block.line_height;
        Self {
            heights,
            origin_y: flow.block.y,
            gap,
            placed: false,
            container: mem::replace(&mut flow.block, track),
            scene: mem::take(&mut flow.scene),
            rows: Vec::new(),
            item: None,
            baseline: None,
            first: flow.atomic.first_baseline.take(),
            last: flow.atomic.baseline.take(),
        }
    }

    pub fn position(&mut self, id: NodeId, link: Option<usize>) {
        // A positioned child cannot create a row or share stretched height.
        let mut point = Block::viewport(self.container.width);
        point.x = self.container.x;
        point.y = self.origin_y;
        position::capture(&mut self.scene, &point, id, link);
    }

    pub fn item(&mut self, rect: Rect, style: &'a Computed, link: Option<usize>, track: f64) {
        let (_, padding) = style.block_edges(track);
        let border = style.border_width;
        let inset = padding.top + padding.bottom + border.top + border.bottom;
        self.item = Some(ItemBox {
            rect,
            style,
            link,
            ceiling: style.height_range(track, None).max + inset,
        });
    }

    pub fn collect(&mut self, flow: &mut Flow<'_>, anonymous: bool) {
        flow.block.gap();
        let first = flow.atomic.first_baseline.take();
        flow.atomic.baseline = None;
        // A fully collapsed text sequence generates no item. Empty element
        // boxes still own a track, including a share of any surplus height.
        if anonymous && first.is_none() && flow.scene.items.is_empty() {
            return;
        }
        let height = mem::take(&mut flow.block.y).max(0.);
        let row = Row {
            scene: mem::take(&mut flow.scene),
            first,
            height,
            item: self.item.take(),
        };
        // Only a definite or minimum height can change earlier tracks. Stream
        // other rows so wide sibling lists do not retain scratch scenes.
        if self.container.height.is_some() || self.heights.min > 0. {
            self.rows.push(row);
        } else {
            self.place(row, 0.);
        }
    }

    pub fn close(mut self, flow: &mut Flow<'_>, inline: bool) {
        self.collect(flow, true);
        let gaps = self.gap * self.rows.len().saturating_sub(1) as f64;
        let natural = gaps + self.rows.iter().map(|r| r.height).sum::<f64>();
        // Auto tracks share only positive free space. A short container
        // retains its declared height while later rows overflow visibly.
        let target = self
            .container
            .height
            .unwrap_or_else(|| self.heights.fit(natural));
        let extra = (target - natural).max(0.) / self.rows.len().max(1) as f64;
        for row in mem::take(&mut self.rows) {
            self.place(row, extra);
        }
        flow.block = self.container;
        flow.scene = self.scene;
        let baseline = self.baseline;
        flow.atomic.first_baseline = self.first.or(baseline);
        flow.atomic.baseline = if inline {
            baseline
        } else {
            baseline.or(self.last)
        };
    }

    fn place(&mut self, mut row: Row<'_>, extra: f64) {
        // Streamed and retained rows share this single gap insertion.
        if std::mem::replace(&mut self.placed, true) {
            self.container.y += self.gap;
        }
        let mut fallback = row.height;
        let mut offset = 0.;
        if let Some(ItemBox {
            mut rect,
            style,
            link,
            ceiling,
        }) = row.item
        {
            let margin = style.margin();
            let auto_top = margin.top == Length::Auto;
            let auto_bottom = margin.bottom == Length::Auto;
            if auto_top {
                offset = if auto_bottom { extra / 2. } else { extra };
            } else if !auto_bottom && style.height() == Length::Auto && !style.display.is_table() {
                rect.height = (rect.height + extra).min(ceiling);
            }
            // The entire stretched border box owns link hits, including
            // transparent space. Paint below descendants in source order.
            fallback = rect.y + rect.height;
            boxes::paint_edges(&mut row.scene, 0, rect, style, style.border_width, link);
            group::close(&mut row.scene, 0, style);
        }
        let y = self.container.y + offset;
        // Inline grids align to the first row, even when later rows have
        // text. Synthesize a baseline at the border edge for empty items.
        self.baseline
            .get_or_insert(y + row.first.unwrap_or(fallback));
        atomic::append(&mut self.scene, row.scene, self.container.x, y);
        self.container.y += row.height + extra;
    }
}
