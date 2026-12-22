use super::*;
use crate::html::parse;

fn body(doc: &Document) -> NodeId {
    let html = doc.get(doc.root()).unwrap().children[0];
    doc.get(html).unwrap().children[1]
}

#[test]
fn moves_preserve_handles_and_reject_cycles_and_stale_ids() {
    let mut doc = parse([b"<p><b>X</b></p>".as_slice()], None).unwrap();
    let root = body(&doc);
    let first = doc.get(root).unwrap().children[0];
    let bold = doc.get(first).unwrap().children[0];
    let span = doc.create_element("SpAn").unwrap();
    doc.append_child(root, span).unwrap();
    doc.append_child(span, bold).unwrap();
    assert!(doc.take_dirty());
    assert!(doc.get(first).unwrap().children.is_empty());
    assert_eq!(doc.get(bold).unwrap().parent, Some(span));
    assert_eq!(doc.append_child(bold, span), Err(EditError::Cycle));
    assert_eq!(doc.append_child(span, span), Err(EditError::Cycle));
    let other = parse([], None).unwrap();
    assert_eq!(doc.remove(body(&other)), Err(EditError::Stale));
    assert_eq!(doc.append_child(root, body(&other)), Err(EditError::Stale));
    assert!(!doc.take_dirty());
    assert_eq!(doc.get(root).unwrap().children, [first, span]);
    doc.remove(span).unwrap();
    assert_eq!(doc.get(root).unwrap().children, [first]);
    assert_eq!(doc.get(span).unwrap().parent, None);
    assert_eq!(doc.get(span).unwrap().children, [bold]);
    doc.set_text_content(span, "new").unwrap();
    assert_eq!(doc.get(bold).unwrap().parent, None);
    let text = doc.get(span).unwrap().children[0];
    assert_eq!(doc.get(text).unwrap().kind, NodeKind::Text("new".into()));
    assert_eq!(doc.remove(text), Err(EditError::NotElement));
    doc.set_text_content(span, "").unwrap();
    assert_eq!(doc.get(text).unwrap().parent, None);
    assert!(doc.get(span).unwrap().children.is_empty());
}

#[test]
fn checks_depth_of_entire_subtree_before_detaching() {
    let mut doc = parse(["<div>".repeat(254).as_bytes()], None).unwrap();
    let mut parent = body(&doc);
    for _ in 0..252 {
        parent = doc.get(parent).unwrap().children[0];
    }
    let a = doc.create_element("a").unwrap();
    let b = doc.create_element("b").unwrap();
    doc.append_child(a, b).unwrap();
    doc.append_child(parent, a).unwrap();
    let deeper = doc.get(parent).unwrap().children[0];
    assert_eq!(doc.append_child(deeper, a), Err(EditError::Limit));
    assert_eq!(doc.get(a).unwrap().parent, Some(parent));
}

#[test]
fn rejects_excess_attributes_and_cumulative_bytes_atomically() {
    let mut doc = parse([], None).unwrap();
    let root = body(&doc);
    for n in 0..256 {
        doc.set_attribute(root, &format!("a{n}"), "").unwrap();
    }
    assert_eq!(doc.set_attribute(root, "new", ""), Err(EditError::Limit));
    doc.set_attribute(root, "A1", "yes").unwrap();
    assert_eq!(doc.create_element("bad name"), Err(EditError::InvalidName));
    let mut doc = parse([], None).unwrap();
    let root = body(&doc);
    doc.set_text_content(root, &"x".repeat((1 << 20) - 1))
        .unwrap();
    doc.set_text_content(root, "y").unwrap();
    assert!(doc.take_dirty());
    assert_eq!(doc.set_text_content(root, "z"), Err(EditError::Limit));
    assert!(!doc.take_dirty());
    let child = doc.get(root).unwrap().children[0];
    assert_eq!(doc.get(child).unwrap().kind, NodeKind::Text("y".into()));
}

#[test]
fn full_arena_cannot_discard_previous_content() {
    let mut doc = parse(["<br>".repeat(99_996).as_bytes()], None).unwrap();
    let root = body(&doc);
    assert_eq!(doc.set_text_content(root, "new"), Err(EditError::Limit));
    assert_eq!(doc.create_element("p"), Err(EditError::Limit));
    assert_eq!(doc.get(root).unwrap().children.len(), 99_996);
}
