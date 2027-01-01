use super::*;

pub(super) struct Item<'a> {
    pub entry: block::Entry<'a>,
    pub wraps: bool,
    pub side: Float,
    pub control: Option<form::Face<'a>>,
    pub image: Option<(
        &'a std::collections::BTreeMap<String, String>,
        Option<Graphic>,
    )>,
}

impl<'a> Item<'a> {
    // Return true when the box consumed its subtree. Floating containers
    // use the same independent sizing and child walk as atomic inlines.
    #[inline(never)]
    pub fn open(
        self,
        contexts: &mut Contexts<'a>,
        pending: &mut Vec<Visit<'a>>,
        lines: &mut Lines<'a>,
        flow: &mut Flow<'a>,
        sizes: &mut atomic::Sizes,
        probe: Option<table::Probe>,
    ) -> bool {
        let Self {
            entry,
            wraps,
            side,
            image,
            control,
        } = self;
        let block::Entry {
            id,
            style,
            link,
            ordinal,
            id_attr,
            ..
        } = entry;
        let edge = InlineBox::new(flow, style, link, id_attr);
        let marker = ordinal
            .filter(|_| side == Float::None)
            .and_then(|n| marker::inside(edge, n));
        let phase = Phase::new(flow, probe);
        let replacement = match image {
            Some((attributes, picture)) => {
                // Pictures keep the same line before and after they arrive.
                let quirks = entry.input.doc.quirks() != crate::html::Quirks::No;
                Replacement::resolve(edge, attributes, picture, quirks, flow, phase)
            }
            None => control.map(|face| Replacement::control(edge, face, flow, phase)),
        };
        if let Some(replacement) = replacement {
            if side != Float::None && flow.atomic.probe.is_none() && probe.is_none() {
                let mut local = Flow::new(Block::viewport(flow.block.width), flow.measure);
                replacement.place(&mut local, 0., replacement.height());
                if let Some(number) = ordinal {
                    let margin = edge.margin();
                    local.block.y = margin.top;
                    marker::emit(&mut local, margin.left, style, link, number);
                }
                let place = (side, style.clears());
                flow.place_float(
                    place,
                    replacement.width(),
                    replacement.height(),
                    local.scene,
                );
            } else if side != Float::None
                && let Some(outer) = flow.atomic.probe.as_mut()
            {
                outer.float(atomic::Widths {
                    minimum: replacement.minimum(),
                    preferred: replacement.width(),
                });
            } else {
                lines.image(replacement, marker, wraps, flow);
            }
            return true;
        }
        if style.display.is_atomic_flow() || side != Float::None {
            if let Some(probe) = probe {
                sizes.cell_span(id, edge, probe, wraps, lines, flow);
                return true;
            }
            contexts.heights = style.height_range(flow.block.width, flow.block.height);
            contexts.atoms.push(atomic::Suspended::open(
                id,
                edge,
                contexts.block_style,
                wraps,
                lines,
                flow,
                sizes,
            ));
            pending.push(Visit::CloseAtomic(side));
            contexts.block_style = style;
            if let Some(number) = ordinal
                && side != Float::None
                && flow.atomic.probe.is_none()
            {
                // Blockification keeps the marker outside the float. The
                // local scene starts at the content edge, inside the border.
                lines.marker = marker::emit(flow, -edge.inset().left, style, link, number);
            }
        } else if edge.needed() {
            lines.start(edge);
            pending.push(Visit::End(edge));
        }
        if let Some(span) = marker {
            lines.word_part(span, style.white_space().wraps(), flow);
        }
        if let Some((attributes, _)) = image {
            if let Some(alt) = attributes.get("alt") {
                lines.text(alt, Inline::new(style, link), style.white_space(), flow);
            }
            return true;
        }
        false
    }
}
