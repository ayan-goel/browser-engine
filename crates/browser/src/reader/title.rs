use engine::html::{Document, NodeKind};

pub(super) fn document_title(doc: &Document) -> String {
    let mut stack = vec![doc.root()];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get(id) else { continue };
        if let NodeKind::Element { name, .. } = &node.kind
            && name == "title"
        {
            return node
                .children
                .iter()
                .filter_map(|id| match &doc.get(*id)?.kind {
                    NodeKind::Text(text) => Some(text.as_str()),
                    _ => None,
                })
                .collect();
        }
        stack.extend(node.children.iter().rev());
    }
    "Offline reader".into()
}
