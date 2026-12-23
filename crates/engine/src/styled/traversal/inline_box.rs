use super::*;

pub(super) struct Entry<'a> {
    pub id: NodeId,
    pub style: &'a Computed,
    pub link: Option<usize>,
    pub ordinal: Option<i64>,
    pub id_attr: Option<&'a String>,
    pub inherited: &'a Computed,
    pub image: Option<Picture>,
    pub name: &'a str,
    pub attributes: &'a std::collections::BTreeMap<String, String>,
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
    ) -> bool {
        let Self {
            id,
            style,
            inherited,
            name,
            image,
            attributes,
            ..
        } = self;
        let edge = InlineBox::new(flow, style, self.link, self.id_attr);
        let marker = self.ordinal.and_then(|n| marker::inside(edge, n));
        if name == "img"
            && let Some(replacement) = Replacement::resolve(edge, attributes, image, flow)
        {
            lines.image(replacement, marker, inherited.white_space().wraps(), flow);
            return true;
        }
        if style.display.is_atomic_flow() {
            let wraps = inherited.white_space().wraps();
            if let Some(probe) = probe {
                sizes.cell_span(id, edge, probe, wraps, lines, flow);
                return true;
            }
            contexts.atoms.push(atomic::Suspended::open(
                id,
                edge,
                contexts.block_style,
                wraps,
                lines,
                flow,
                sizes,
            ));
            pending.push(Visit::CloseAtomic);
            contexts.block_style = style;
        } else if edge.needed() {
            lines.start(edge);
            pending.push(Visit::End(edge));
        }
        if let Some(span) = marker {
            lines.word_part(span, style.white_space().wraps(), flow);
        }
        if name == "img" {
            if let Some(alt) = attributes.get("alt") {
                lines.text(
                    alt,
                    Inline::new(style, self.link),
                    style.white_space(),
                    flow,
                );
            }
            return true;
        }

        false
    }
}
