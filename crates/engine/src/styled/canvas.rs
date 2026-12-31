//! The page's own background, which covers more than any box (ADR 249).
use super::*;
use crate::html::Document;
use crate::layout::Canvas;

/// CSS Backgrounds 3 §2.11: the root element's background covers the whole
/// canvas. A root without one passes on the background of its first body.
pub(super) struct Source {
    canvas: Option<Canvas>,
    owner: Option<(NodeId, Computed)>,
}

impl Source {
    pub fn find(doc: &Document, styles: &HashMap<NodeId, Computed>) -> Self {
        let none = Self {
            canvas: None,
            owner: None,
        };
        let element = |id: &NodeId| match doc.get(*id).map(|node| &node.kind) {
            Some(NodeKind::Element { name, .. }) => Some(name.as_str()),
            _ => None,
        };
        let children = |id| doc.get(id).map_or(&[][..], |node| &node.children);
        let Some(&root) = children(doc.root()).iter().find(|id| element(id).is_some()) else {
            return none;
        };
        let body = || {
            let found = children(root).iter().find(|id| element(id) == Some("body"));
            found.copied()
        };
        let visible = |id| {
            let style = styles.get(&id)?;
            (style.display != Display::None).then_some((id, style))
        };
        let Some(first) = visible(root) else {
            return none;
        };
        let Some((id, style)) = [Some(first), body().and_then(visible)]
            .into_iter()
            .flatten()
            .find(|(_, style)| style.background & 255 != 0 || style.pictured())
        else {
            return none;
        };
        // Its own box must not paint the same layer again. One plain opaque
        // color looks the same either way, so ordinary pages copy no style.
        let twice = style.background & 255 != 255 || style.pictured() || style.has_radius();
        Self {
            canvas: Some(Canvas {
                color: style.background,
                gradient: style.gradient(),
                backdrop: style.backdrop().and_then(|stack| stack.at),
                left: 0.,
                width: 0.,
                height: 0.,
            }),
            owner: twice.then(|| (id, style.without_background())),
        }
    }

    /// The style a box is laid out with. Only the background can differ.
    pub fn style<'a>(&'a self, id: NodeId, style: &'a Computed) -> &'a Computed {
        match &self.owner {
            Some((owner, bare)) if *owner == id => bare,
            _ => style,
        }
    }

    /// A gradient is sized by the root box, which spans the finished page.
    pub fn finish(&self, width: f64, height: f64) -> Option<Canvas> {
        let canvas = self.canvas.as_ref()?;
        Some(Canvas {
            width,
            height,
            ..*canvas
        })
    }
}
