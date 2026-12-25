//! Documents that no markup can state, such as a link standing where a cell
//! belongs. The parser moves it out of the table, but a script may still
//! build that tree, so layout has to handle it. Elements written as `x-td`
//! are renamed to `td` through the same edits that a script would use.
use engine::html::{Document, NodeId, NodeKind, parse};

pub fn document(html: &str) -> Document {
    let mut doc = parse([html.as_bytes()], None).unwrap();
    if html.contains("<x-") {
        let root = doc.root();
        rename(&mut doc, root);
    }
    doc
}

fn rename(doc: &mut Document, id: NodeId) -> NodeId {
    let node = doc.get(id).unwrap();
    let old = node.children.clone();
    let new: Vec<_> = old.iter().map(|&child| rename(doc, child)).collect();
    let element = |doc: &Document, id| match &doc.get(id).unwrap().kind {
        NodeKind::Element { name, attributes } => Some((name.clone(), attributes.clone())),
        _ => None,
    };
    let own = element(doc, id);
    let renamed = own
        .as_ref()
        .and_then(|(name, attributes)| Some((name.strip_prefix("x-")?, attributes)));
    if renamed.is_none() && old == new {
        return id;
    }
    let target = match renamed {
        Some((name, attributes)) => {
            let target = doc.create_element(name).unwrap();
            for (key, value) in attributes {
                doc.set_attribute(target, key, value).unwrap();
            }
            target
        }
        None => id,
    };
    // Edits append elements only. Text survives where it is the only child.
    if let [text] = new[..]
        && let NodeKind::Text(text) = &doc.get(text).unwrap().kind
    {
        let text = text.clone();
        doc.set_text_content(target, &text).unwrap();
        return target;
    }
    for &child in &old {
        if element(doc, child).is_some() {
            doc.remove(child).unwrap();
        }
    }
    for child in new {
        assert!(element(doc, child).is_some(), "text beside a renamed child");
        doc.append_child(target, child).unwrap();
    }
    target
}
