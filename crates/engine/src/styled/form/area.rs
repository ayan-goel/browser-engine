//! A box for several lines of text, shown with the lines it starts with.
use super::*;

// Only two references, so that a span on a line stays small.
#[derive(Clone, Copy)]
pub(in crate::styled) struct Area<'a> {
    pub doc: &'a Overlay<'a>,
    pub node: &'a Node,
}

impl<'a> Area<'a> {
    fn attribute(self, key: &str) -> Option<&'a str> {
        match &self.node.kind {
            NodeKind::Element { attributes, .. } => attributes.get(key).map(String::as_str),
            _ => None,
        }
    }

    fn count(self, key: &str, usual: u16) -> f64 {
        // A malformed count must not reserve an arbitrarily large box.
        let own = self.attribute(key).and_then(|n| n.trim().parse().ok());
        f64::from(own.filter(|n| (1..=1000).contains(n)).unwrap_or(usual))
    }

    /// The text to show and whether it is only a hint. The parser gives a
    /// text area exactly one text child, or none.
    fn shown(self) -> (&'a str, bool) {
        let first = self.node.children.first();
        match first
            .and_then(|&id| self.doc.get(id))
            .map(|node| &node.kind)
        {
            Some(NodeKind::Text(text)) if !text.is_empty() => (text, false),
            _ => (self.attribute("placeholder").unwrap_or_default(), true),
        }
    }

    pub fn intrinsic(self, style: &Computed, measure: Measure<'_>) -> (f64, f64) {
        let line = style.line_height.max(style.font.size);
        (
            self.count("cols", 20) * measure("0", style.font),
            self.count("rows", 2) * line,
        )
    }

    pub fn paint(self, flow: &mut Flow<'_>, bounds: Rect, edge: InlineBox<'_>) {
        let (text, hint) = self.shown();
        if text.is_empty() {
            return;
        }
        // The text wraps in a scene of its own, so that nothing outside of
        // the box sees its lines and one clip cuts all that does not fit.
        let mut local = Flow::new(Block::viewport(bounds.width), flow.measure);
        local.block.line_height = edge.style.line_height;
        let mut lines = Lines::for_block(edge.style);
        let mut style = Inline::new(edge.style, edge.link);
        if hint {
            style.color = HINT;
        }
        let mode = edge.style.white_space();
        if mode.preserves_breaks() {
            // A hard break below the clip cannot affect any visible line.
            for part in text.split_inclusive('\n') {
                if local.block.y >= bounds.height {
                    break;
                }
                lines.text(part, style, mode, &mut local);
            }
        } else {
            lines.text(text, style, mode, &mut local);
        }
        lines.finish(&mut local, None);
        let mut scene = local.scene;
        let clip = Rect {
            x: 0.,
            y: 0.,
            ..bounds
        };
        // This text-only scene emits runs in line order. Drop the invisible
        // suffix from the text projection as well as the display list.
        let visible = scene.runs.partition_point(|run| run.y < clip.height);
        scene.runs.truncate(visible);
        scene.items.retain_mut(|item| {
            item.clip = Some(clip);
            item.bounds.y < clip.height
        });
        scene.height = 0.;
        atomic::append(&mut flow.scene, scene, bounds.x, bounds.y);
    }
}
