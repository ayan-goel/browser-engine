use super::*;

pub(super) struct Entry<'a> {
    pub id: NodeId,
    pub style: &'a Computed,
    pub link: Option<usize>,
    pub ordinal: Option<i64>,
    pub id_attr: Option<&'a String>,
    pub root: bool,
    pub used_width: Option<f64>,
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
            id,
            style,
            link,
            ordinal,
            id_attr,
            root,
            used_width,
        } = self;
        contexts
            .suspended
            .push(lines.finish_block(flow, Default::default()));
        if style.display.independent() {
            flow.contain_floats();
        }
        if probe.is_some() {
            contexts.widths.open(flow, style, lines);
        }
        if let Some(intrinsic) = flow.atomic.probe.as_mut() {
            sizes.blocks.push(std::mem::take(intrinsic));
        }
        let item = contexts.block_style.display.is_grid();
        let fit = item && grid::fits_content(style);
        let mut dimensions = flow.block.dimensions(style);
        dimensions.0 = used_width.or(dimensions.0);
        if fit && flow.atomic.probe.is_none() && probe.is_none() {
            dimensions.0 = Some(grid::fit(id, style, &flow.block, sizes));
        }
        let (start, child) = BoxStart::open(
            &mut flow.block,
            style,
            &flow.scene,
            dimensions,
            root || style.positioned() || style.display.independent() || item,
        );
        let parent = std::mem::replace(&mut flow.block, child);
        if let Some(number) = ordinal {
            lines.marker = marker::emit(flow, start.left, style, link, number);
        }
        // Restore the block's alignment and tab grid together after the child.
        pending.push(Visit::Close(start, parent, contexts.block_style, link));
        if flow.atomic.probe.is_some() && (style.positioned() || style.display.is_grid() || fit) {
            pending.push(Visit::MeasureBox(id));
        }
        contexts.block_style = style;
        lines.block_style = Some(style);
        if let Some(anchor) = id_attr {
            flow.scene
                .anchors
                .entry(anchor.clone())
                .or_insert(flow.block.y);
        }
    }
}

impl Entry<'_> {
    pub fn image(
        self,
        lines: &mut Lines<'_>,
        flow: &mut Flow<'_>,
        attributes: &std::collections::BTreeMap<String, String>,
        image: Option<Picture>,
        probe: Option<table::Probe>,
    ) {
        lines.finish(flow, None);
        if probe.is_some() {
            lines.widest = lines
                .widest
                .max(table::image_width(flow, self.style, attributes, image));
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
                self.link,
                self.ordinal,
                self.id_attr,
            );
        }
    }
}
