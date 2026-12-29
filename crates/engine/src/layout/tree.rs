use super::{Flow, Style};
use crate::html::{Document, NodeId, NodeKind};

impl Style {
    fn inherit(mut self, tag: &str) -> Self {
        match tag {
            "b" | "strong" => self.font.bold = true,
            "em" | "i" => self.font.italic = true,
            "pre" | "code" => {
                self.pre |= tag == "pre";
                self.font.face = super::Typeface::Mono;
                self.font.size = 16.;
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.font.bold = true;
                self.font.size = match tag {
                    "h1" => 39.,
                    "h2" => 27.,
                    "h3" => 23.,
                    _ => 19.,
                }
            }
            _ => {}
        }
        self
    }
}

fn margins(tag: &str) -> Option<(f64, f64)> {
    match tag {
        "h1" => Some((8., 16.)),
        "h2" | "h3" | "h4" | "h5" | "h6" => Some((26., 10.)),
        "p" | "pre" | "ul" | "ol" | "blockquote" => Some((14., 14.)),
        "li" => Some((6., 6.)),
        "main" | "div" | "section" | "article" | "header" | "footer" | "nav" | "aside" | "body" => {
            Some((0., 0.))
        }
        _ => None,
    }
}

impl Flow<'_> {
    pub(super) fn visit(
        &mut self,
        doc: &Document,
        id: NodeId,
        inherited: Style,
        marker: Option<String>,
    ) {
        // Only follow the parser's bounded tree. Foreign document handles yield
        // no runs and cannot expose nodes from a previous navigation.
        let Some(node) = doc.get(id) else {
            return;
        };
        let (name, attrs) = match &node.kind {
            NodeKind::Document => return self.children(doc, &node.children, inherited, ""),
            NodeKind::Text(value) => return self.text(value, inherited),
            NodeKind::Element { name, attributes } => (name.as_str(), attributes),
            _ => return,
        };
        if matches!(
            name,
            "head"
                | "title"
                | "script"
                | "style"
                | "template"
                | "svg"
                | "iframe"
                | "noembed"
                | "noframes"
        ) || attrs.contains_key("hidden")
        {
            return;
        }
        let margin = margins(name);
        if let Some((before, _)) = margin {
            self.block(before);
        }
        let mut style = inherited.inherit(name);
        if name == "a" {
            if let Some(href) = attrs.get("href") {
                style.link = Some(self.scene.links.len());
                self.scene.links.push(href.clone());
            }
        }

        let first = self.scene.runs.len();
        let fallback_y = self.y;
        let anchor = attrs
            .get("id")
            .filter(|id| !self.scene.anchors.contains_key(*id));
        if let Some(id) = anchor {
            self.scene.anchors.insert(id.clone(), fallback_y);
        }
        if let Some(marker) = marker {
            self.marker(marker, style.font);
        }
        if name == "br" {
            self.break_line(style.font);
        } else {
            let left = self.left;
            if matches!(name, "ul" | "ol" | "blockquote") {
                self.left += 32.;
            }
            self.children(doc, &node.children, style, name);
            self.left = left;
        }

        // Inline text may wrap before the first glyph. Resolve the anchor to
        // its painted line, preserving the first matching ID in tree order.
        if let (Some(id), Some(run)) = (anchor, self.scene.runs.get(first)) {
            self.scene.anchors.insert(id.clone(), run.y);
        }
        if style.link != inherited.link && self.scene.runs.len() == first {
            self.scene.links.pop();
        }
        if let Some((_, after)) = margin {
            self.block(after);
        }
    }

    fn children(&mut self, doc: &Document, children: &[NodeId], style: Style, parent: &str) {
        let mut count = 0;
        for id in children {
            let marker = match doc.get(*id).map(|node| &node.kind) {
                Some(NodeKind::Element { name, attributes })
                    if name == "li" && !attributes.contains_key("hidden") =>
                {
                    if parent == "ol" {
                        count += 1;
                        Some(format!("{count}."))
                    } else {
                        Some("•".into())
                    }
                }
                _ => None,
            };
            self.visit(doc, *id, style, marker);
        }
    }
}
