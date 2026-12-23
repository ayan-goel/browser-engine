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

#[test]
fn deleting_an_attribute_invalidates_only_on_change_and_never_refunds_bytes() {
    let mut doc = parse([], None).unwrap();
    let root = body(&doc);
    let other = parse([], None).unwrap();
    doc.set_attribute(root, "data-x", &"a".repeat((1 << 20) - 6))
        .unwrap();
    assert!(doc.take_dirty());
    assert_eq!(
        doc.remove_attribute(body(&other), "data-x"),
        Err(EditError::Stale)
    );
    assert_eq!(
        doc.remove_attribute(doc.root(), "data-x"),
        Err(EditError::NotElement)
    );
    assert_eq!(
        doc.remove_attribute(root, "bad key"),
        Err(EditError::InvalidName)
    );
    assert!(!doc.take_dirty());
    doc.remove_attribute(root, "DATA-X").unwrap();
    assert!(doc.take_dirty());
    doc.remove_attribute(root, "data-x").unwrap();
    assert_eq!(doc.set_attribute(root, "x", ""), Err(EditError::Limit));
    assert!(!doc.take_dirty());
}

#[test]
fn a_refused_batch_preserves_both_parents_and_the_dirty_flag() {
    let mut doc = parse(["<div>".repeat(254).as_bytes()], None).unwrap();
    let parent = body(&doc);
    let mut deep = parent;
    for _ in 0..253 {
        deep = doc.get(deep).unwrap().children[0];
    }
    let a = doc.create_element("a").unwrap();
    let b = doc.create_element("b").unwrap();
    let c = doc.create_element("c").unwrap();
    doc.append_children(parent, &[a, b]).unwrap();
    doc.append_child(b, c).unwrap();
    let other = parse([], None).unwrap();
    assert!(doc.take_dirty());
    for (bad, reason) in [
        (parent, EditError::Cycle),
        (body(&other), EditError::Stale),
        (doc.root(), EditError::NotElement),
        (b, EditError::Limit),
    ] {
        assert_eq!(doc.append_children(deep, &[a, bad]), Err(reason));
        assert_eq!(doc.get(a).unwrap().parent, Some(parent));
        assert_eq!(&doc.get(parent).unwrap().children[1..], &[a, b]);
        assert!(!doc.take_dirty());
    }
    doc.append_children(deep, &[]).unwrap();
    assert!(!doc.take_dirty());
    doc.append_children(deep, &[a, b, c, a]).unwrap();
    assert_eq!(&doc.get(deep).unwrap().children[1..], &[b, c, a]);
    assert!(doc.get(b).unwrap().children.is_empty());
    assert!(doc.take_dirty());
}
