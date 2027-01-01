//! What a public page costs before its pictures, in the guest's fuel.
use crate::Resource;
use engine::html::{Document, NodeKind};
use std::collections::BTreeMap;

/// Fitted to the scans of thirty front pages and articles. Most are within a
/// quarter, and the rest have the fallback without large pictures.
///
/// A script costs only its skipping. Every element is matched against the
/// rules, so large sheets and long documents multiply.
pub(super) fn page(doc: &Document, html: usize, resources: &BTreeMap<String, Resource>) -> u64 {
    let (mut script, mut style, mut elements) = (0, 0, 0_u64);
    let mut stack = vec![doc.root()];
    while let Some(node) = stack.pop().and_then(|id| doc.get(id)) {
        stack.extend(&node.children);
        let NodeKind::Element { name, .. } = &node.kind else {
            continue;
        };
        elements += 1;
        let held = match name.as_str() {
            "script" => &mut script,
            "style" => &mut style,
            _ => continue,
        };
        for child in node.children.iter().filter_map(|id| doc.get(*id)) {
            if let NodeKind::Text(text) = &child.kind {
                *held += text.len() as u64;
            }
        }
    }
    let markup = (html as u64).saturating_sub(script + style);
    let linked = resources.values().map(|part| match part {
        Resource::Sheet(css) => css.len() as u64,
        Resource::Image(_) => 0,
    });
    let css = style + linked.sum::<u64>();
    let styles = 1000 * css + css * elements / 2;
    let layout = 120_000 * elements;
    300_000_000 + 100 * script + 600 * markup + styles + layout
}

#[cfg(test)]
#[test]
fn script_is_light_and_rules_weigh_on_every_element() {
    let weigh = |html: String, css: usize| {
        let (doc, _) = super::page_document(html.as_bytes()).unwrap();
        let sheet = Resource::Sheet(" ".repeat(css));
        page(&doc, html.len(), &[("a".into(), sheet)].into())
    };
    let text = |tag: &str| format!("<{tag}>{}</{tag}>", "x".repeat(1_000_000));
    assert!(weigh(text("script"), 0) < 450_000_000);
    assert!(weigh(text("p"), 0) > 900_000_000);
    let many = "<p>".repeat(4_000);
    let (light, heavy) = (weigh(many.clone(), 0), weigh(many, 1_000_000));
    assert!((2_900_000_000..3_100_000_000).contains(&(heavy - light)));
}
