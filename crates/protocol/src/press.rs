//! Elements that answer a press. The script worker numbers them in the page
//! it returns, and the renderer only repeats the number under the pointer.
use engine::html::{Document, NodeId, NodeKind};
use engine::map::HashMap;

const PREFIX: &str = "\u{1f}press:";
const MARK: &str = "data-be-press";

/// The number that this hit names.
///
/// INVARIANT: It is only meant for the worker that numbered the page. A page
/// can write the mark itself and then reach no more than its own elements.
pub fn press_target(target: &str) -> Option<u32> {
    digits(target.strip_prefix(PREFIX)?)
}

fn digits(text: &str) -> Option<u32> {
    ((1..=6).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())?
}

pub(crate) fn marked(doc: &Document) -> HashMap<NodeId, String> {
    let mut out = HashMap::default();
    let mut stack = vec![doc.root()];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get(id) else { continue };
        if let NodeKind::Element { attributes, .. } = &node.kind
            && let Some(number) = attributes.get(MARK).and_then(|text| digits(text))
        {
            out.insert(id, format!("{PREFIX}{number}"));
        }
        stack.extend_from_slice(&node.children);
    }
    out
}

#[cfg(test)]
#[test]
fn only_a_short_number_names_an_element() {
    assert_eq!(press_target("\u{1f}press:120"), Some(120));
    for bad in [
        "press:1",
        "\u{1f}press:",
        "\u{1f}press:+1",
        "\u{1f}press:1234567",
        "\u{1f}open:1",
    ] {
        assert_eq!(press_target(bad), None, "{bad}");
    }
}
