//! Block pictures and controls, which have no children to walk.
use super::{block::Entry, *};

impl Entry<'_> {
    #[inline(never)]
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
        let room = flow.beside_replaced(style, width, height);
        let (mut start, mut child) = BoxStart::open(
            &mut flow.block,
            style,
            &flow.scene,
            (Some(width), Some(height)),
            boxes::Ahead::Separate,
        );
        start.pass(&mut child, &flow.block, style, &room);
        if !room.narrows() {
            start.share_spare(&mut child, &flow.block, style, self.share);
        }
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
        flow.resume_floats(room.outer);
    }

    #[inline(never)]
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
