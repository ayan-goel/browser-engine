use super::*;
use crate::css::{ListStyleType, Sides};

pub(super) struct Entry<'a> {
    pub input: &'a Input<'a>,
    pub id: NodeId,
    pub style: &'a Computed,
    pub link: Option<usize>,
    pub ordinal: Option<i64>,
    pub id_attr: Option<&'a String>,
    pub root: bool,
    pub used_width: Option<f64>,
    /// Part of the spare width that the container puts on the left.
    pub share: f64,
}

impl<'a> Entry<'a> {
    #[inline(never)]
    pub fn open(
        self,
        contexts: &mut Contexts<'a>,
        pending: &mut Vec<Visit<'a>>,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'a>,
        sizes: &mut atomic::Sizes,
        probe: Option<table::Probe>,
    ) {
        let Self {
            input,
            id,
            style,
            link,
            ordinal,
            id_attr,
            root,
            used_width,
            share,
        } = self;
        contexts
            .suspended
            .push(lines.finish_block(flow, Default::default()));
        let item = contexts.block_style.display.is_grid();
        let measuring = probe.is_some() || flow.atomic.probe.is_some();
        if !measuring
            && matches!(input.doc.get(id).map(|node| &node.kind),
                Some(NodeKind::Element { name, .. }) if name == "legend")
            && let Some(legend) = Legend::open(input, id, contexts.block_style, pending, flow)
        {
            pending.push(Visit::Legend(legend));
        }
        let clipping = !item && style.clips_block();
        // Contain the floats: this box and its parent's height both continue
        // below the lowest one.
        let clearing = flow.floating().meets(style.clears());
        // Such a box contains its own floats and never overlaps outer ones.
        let apart = !item && (clipping || style.display.independent());
        let independent =
            root || clipping || style.positioned() || style.display.independent() || item;
        let ahead = if independent {
            boxes::Ahead::Separate
        } else if measuring || flow.block.is_leading() && !clearing {
            // Widths do not depend on margins, and a leading block already
            // looked past this box.
            boxes::Ahead::Joins(Default::default())
        } else {
            let leading = boxes::Leading {
                input,
                floats: if clearing {
                    Sides::NONE
                } else {
                    flow.floating()
                },
            };
            boxes::Ahead::Joins(leading.margins(id, style, flow.block.width))
        };
        let margins = ahead.with(style, flow.block.width);
        if clearing {
            flow.clear_floats(style.clears(), margins);
        }
        // A grid item closes with its row, once its height is known.
        let group = (!item && !measuring)
            .then(|| group::Scope::begin(flow, style))
            .flatten();
        let phase = Phase::new(flow, probe);
        contexts.heights = style.height_range(flow.block.width, flow.block.height);
        if probe.is_some() {
            contexts.widths.open(flow, style, lines, phase);
        }
        if let Some(intrinsic) = flow.atomic.probe.as_mut() {
            sizes.blocks.push(std::mem::take(intrinsic));
        }
        let fit = item && grid::fits_content(style);
        let mut dimensions = flow.block.dimensions(style, phase);
        let mut room = floats::Beside::default();
        if apart && flow.floats.is_some() {
            let inset = style.horizontal_inset(flow.block.width);
            let least = style.width_range(Some(flow.block.width)).min;
            let width = dimensions.0.unwrap_or(least) + inset;
            room = flow.beside(
                style,
                floats::Need {
                    margins,
                    height: None,
                    fits: &|space| width <= space,
                },
            );
            if room.narrows() {
                let fill = || room.fill(style, flow.block.width);
                dimensions.0 = Some(dimensions.0.unwrap_or_else(fill));
            }
        }
        dimensions.0 = used_width.or(dimensions.0);
        if fit && flow.atomic.probe.is_none() && probe.is_none() {
            dimensions.0 = Some(grid::fit(id, style, &flow.block, sizes));
        }
        if let Some(hug) = style.hug().filter(|_| !measuring && dimensions.0.is_none()) {
            dimensions.0 = sizes.hug(id, hug, style, &flow.block);
        }
        // Use the width left by floats and grid placement. Only an
        // automatic height inferred here may grow to fit descendants.
        if style.positioned() && dimensions.1.is_none() && !measuring {
            dimensions.1 = position::stretch(style, &flow.block);
        }
        let automatic = dimensions.1.is_none();
        if !measuring && !style.display.is_table() {
            dimensions = flow.block.preferred(style, dimensions);
        }
        let (mut start, mut child) =
            BoxStart::open(&mut flow.block, style, &flow.scene, dimensions, ahead);
        start.grow_for_content =
            automatic && dimensions.1.is_some() && aspect::content_floor(style);
        start.pass(&mut child, &flow.block, style, &room);
        if !item && !room.narrows() {
            start.share_spare(&mut child, &flow.block, style, share);
        }
        if let Some(port) = contexts.ports.last_mut() {
            port.include(
                contexts.atoms.len(),
                contexts.grids.len(),
                start.left + start.width,
            );
        }
        if let Some(group) = group {
            pending.push(Visit::Group(group));
        }
        if style.relative() && !measuring && !item && !root {
            // Stack order applies the element's transform before moving
            // its completed layer, and its parent's clip afterwards.
            pending.push(Visit::Relative(Box::new(relative::Scope::open(
                input,
                id,
                flow,
                start.border_start(),
                independent,
            ))));
        }
        if let Some(transform) = style.block_transform()
            && !item
            && flow.atomic.probe.is_none()
            && probe.is_none()
        {
            pending.push(Visit::Transform(transform::Scope::begin(
                &mut flow.scene,
                start.border_start(),
                transform,
            )));
        }
        if !measuring && let Some(crop) = crop::Scope::open(flow, start.border_start(), style) {
            pending.push(Visit::Crop(crop));
        }
        let parent = std::mem::replace(&mut flow.block, child);
        if independent {
            lines.marker = None;
        }
        let ordinal = ordinal.filter(|_| style.list_style_type != ListStyleType::None);
        if let Some(number) = ordinal.filter(|_| !style.list_inside()) {
            let own = marker::emit(flow, start.left, style, link, number);
            lines.marker = marker::Outside::join(lines.marker, own);
        }
        if room.outer.is_some() {
            pending.push(Visit::Floats(room.outer));
        }
        // Restore the block's alignment and tab grid together after the child.
        pending.push(Visit::Close(start, parent, contexts.block_style, link));
        if flow.atomic.probe.is_some()
            && (style.positioned() || style.display.is_grid() || fit || style.hug().is_some())
        {
            pending.push(Visit::MeasureBox(id));
        }
        contexts.block_style = style;
        lines.enter(style);
        if let Some(number) = ordinal.filter(|_| style.list_inside()) {
            lines.lead(InlineBox::new(flow, style, link, None), number, flow);
        }
        if let Some(anchor) = id_attr {
            flow.scene
                .anchors
                .entry(anchor.clone())
                .or_insert(flow.block.y);
        }
        if clipping && probe.is_none() && flow.atomic.probe.is_none() {
            contexts
                .ports
                .push(overflow::Port::open(contexts, flow, id, style));
        }
    }
}
