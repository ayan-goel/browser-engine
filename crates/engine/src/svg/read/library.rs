//! The elements of a document that drawings refer to by name.
use super::*;

/// Named parts of a document, which one drawing may borrow from another.
pub struct Library<'d> {
    doc: &'d Document,
    pub(super) ids: HashMap<&'d str, NodeId>,
}

impl<'d> Library<'d> {
    pub fn new(doc: &'d Document) -> Self {
        let mut ids = HashMap::default();
        let mut stack = vec![doc.root()];
        while let Some(node) = stack.pop().and_then(|id| Some((id, doc.get(id)?))) {
            let (at, node) = node;
            if let NodeKind::Foreign { attributes, .. } | NodeKind::Element { attributes, .. } =
                &node.kind
                && let Some(id) = attributes.get("id")
            {
                // The first of several equal names wins.
                ids.entry(id.as_str()).or_insert(at);
            }
            stack.extend(node.children.iter().rev());
        }
        Self { doc, ids }
    }

    pub(super) fn element(&self, id: NodeId) -> Option<(&'d str, &'d Attributes, &'d [NodeId])> {
        let node = self.doc.get(id)?;
        match &node.kind {
            NodeKind::Foreign { name, attributes } | NodeKind::Element { name, attributes } => {
                Some((name, attributes, &node.children))
            }
            _ => None,
        }
    }

    /// `css` returns the declarations that page rules give an element.
    pub fn drawing(
        &self,
        id: NodeId,
        inherited: Inherited,
        css: &dyn Fn(NodeId) -> Option<&'d str>,
    ) -> Option<Drawing> {
        let (_, attributes, _) = self.element(id)?;
        let side = |name: &str| {
            let text = attributes.get(name)?;
            // A percentage leaves the size to the box around the drawing.
            (!text.contains('%')).then(|| length(text, 0.))?
        };
        let (width, height) = (side("width"), side("height"));
        let view = view(attributes);
        let size = view.map_or_else(
            || (width.unwrap_or(300.), height.unwrap_or(150.)),
            |[_, _, w, h]| (w, h),
        );
        let mut rules = Rules::default();
        self.rules(id, &mut rules, 0);
        let mut reader = Reader {
            library: self,
            css,
            rules,
            size,
            tolerance: size.0.max(size.1) / 3000.,
            shapes: Vec::new(),
            points: MAX_POINTS,
            nodes: MAX_NODES,
        };
        let mut style = Style::new(inherited);
        reader.present((id, "svg"), attributes, &mut style);
        reader.children(id, Matrix::ONE, &style, None, 0);
        Some(Drawing {
            width: width.filter(|w| *w > 0.),
            height: height.filter(|h| *h > 0.),
            view,
            fit: fit(attributes),
            shapes: reader.shapes,
        })
    }

    fn rules(&self, id: NodeId, rules: &mut Rules, depth: usize) {
        let Some((_, _, children)) = self.element(id).filter(|_| depth < MAX_DEPTH) else {
            return;
        };
        for &child in children {
            if let Some(("style", _, texts)) = self.element(child) {
                for text in texts {
                    if let Some(NodeKind::Text(css)) = self.doc.get(*text).map(|n| &n.kind) {
                        rules.add(css);
                    }
                }
            } else {
                self.rules(child, rules, depth + 1);
            }
        }
    }
}

pub(super) fn view(attributes: &Attributes) -> Option<[f64; 4]> {
    let v: [f64; 4] = numbers(attributes.get("viewBox")?)?.try_into().ok()?;
    (v[2] > 0. && v[3] > 0.).then_some(v)
}

pub(super) fn fit(attributes: &Attributes) -> Fit {
    let text = attributes
        .get("preserveAspectRatio")
        .map_or("", String::as_str);
    let along = |low: &str, high: &str| {
        if text.contains(low) {
            0.
        } else if text.contains(high) {
            1.
        } else {
            0.5
        }
    };
    Fit {
        stretch: text.contains("none"),
        slice: text.contains("slice"),
        align: (along("xMin", "xMax"), along("YMin", "YMax")),
    }
}
