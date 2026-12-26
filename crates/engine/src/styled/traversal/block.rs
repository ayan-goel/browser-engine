use super::*;
use crate::css::ListStyleType;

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
        let clipping = !item && style.clips_block();
        // Contain the floats: this box and its parent's height both continue
        // below the lowest one.
        let clearing = style.clears() && flow.floats.is_some();
        if (clipping || style.display.independent()) && !clearing {
            flow.contain_floats();
        }
        let measuring = probe.is_some() || flow.atomic.probe.is_some();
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
                floats: flow.floats.is_some() && !clearing,
            };
            boxes::Ahead::Joins(leading.margins(id, style, flow.block.width))
        };
        if clearing {
            flow.clear_floats(ahead.with(style, flow.block.width));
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
        dimensions.0 = used_width.or(dimensions.0);
        if fit && flow.atomic.probe.is_none() && probe.is_none() {
            dimensions.0 = Some(grid::fit(id, style, &flow.block, sizes));
        }
        let (mut start, mut child) =
            BoxStart::open(&mut flow.block, style, &flow.scene, dimensions, ahead);
        if !item {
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
        let parent = std::mem::replace(&mut flow.block, child);
        if independent {
            lines.marker = None;
        }
        let ordinal = ordinal.filter(|_| style.list_style_type != ListStyleType::None);
        if let Some(number) = ordinal.filter(|_| !style.list_inside()) {
            let own = marker::emit(flow, start.left, style, link, number);
            lines.marker = marker::Outside::join(lines.marker, own);
        }
        // Restore the block's alignment and tab grid together after the child.
        pending.push(Visit::Close(start, parent, contexts.block_style, link));
        if flow.atomic.probe.is_some() && (style.positioned() || style.display.is_grid() || fit) {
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

impl Entry<'_> {
    pub fn control(
        self,
        lines: &mut Lines<'_>,
        flow: &mut Flow<'_>,
        face: form::Face<'_>,
        probe: Option<table::Probe>,
    ) {
        lines.finish(flow, None);
        lines.marker = None;
        let style = self.style;
        let edge = InlineBox::new(flow, style, self.link, self.id_attr);
        let (width, height) = face.size(style, flow, Phase::new(flow, probe));
        // Intrinsic passes need the whole margin box but no display items.
        if let Some(intrinsic) = flow.atomic.probe.as_mut() {
            let widths = atomic::Widths::replaced(width, edge);
            intrinsic.widths.include(widths);
            return;
        }
        if probe.is_some() {
            let width = Phase::new(flow, probe).replaced(style, width);
            lines.widest = lines
                .widest
                .max(flow.block.x + edge.left() + width + edge.right());
            return;
        }
        flow.contain_floats();
        let (mut start, mut child) = BoxStart::open(
            &mut flow.block,
            style,
            &flow.scene,
            (Some(width), Some(height)),
            boxes::Ahead::Separate,
        );
        start.share_spare(&mut child, &flow.block, style, self.share);
        edge.locate(&mut flow.scene, start.y);
        let bounds = Rect {
            x: child.x,
            y: child.y,
            width,
            height,
        };
        if let Some(number) = self.ordinal {
            marker::emit(flow, start.left, style, self.link, number);
        }
        let rect = start
            .finish(child, &mut flow.block, style, &mut flow.scene)
            .expect("controls have independent boxes");
        let first = flow.scene.items.len();
        boxes::paint_edges(
            &mut flow.scene,
            first,
            rect,
            style,
            style.border_width,
            self.link,
        );
        face.paint(flow, bounds, edge);
        group::close(&mut flow.scene, first, style);
    }

    pub fn image(
        self,
        lines: &mut Lines<'_>,
        flow: &mut Flow<'_>,
        attributes: &std::collections::BTreeMap<String, String>,
        image: Option<Graphic>,
        probe: Option<table::Probe>,
    ) {
        lines.finish(flow, None);
        if let Some(probe) = probe {
            let width = table::image_width(flow, self.style, attributes, image, probe);
            lines.widest = lines.widest.max(width);
        }
        lines.marker = None;
        if let Some(intrinsic) = flow.atomic.probe.as_mut() {
            intrinsic.image(self.style, attributes, image, flow.measure);
        } else {
            flow.contain_floats();
            picture::block(
                flow,
                self.style,
                attributes,
                image,
                (self.link, self.ordinal, self.id_attr),
                self.share,
            );
        }
    }
}
