//! Default styles that differ in quirks mode. ADR 250 names each quirk and
//! the ones left out.
use super::*;

/// How many neighbors a margin check may look past. Real pages have a few
/// comments and spaces there, and a hostile one must not be rescanned for
/// every paragraph.
const NEIGHBORS: usize = 16;

pub(in crate::css) fn apply(
    doc: &Document,
    id: NodeId,
    owner: Option<NodeId>,
    name: &str,
    page: Option<u32>,
    style: &mut Specified,
) {
    if matches!(name, "li" | "ol" | "ul" | "dir" | "menu") {
        let (list, item) = surroundings(doc, owner);
        if !list && (name == "li" || item) {
            list_style::loose(style, name == "li");
        }
    }
    match name {
        "table" => {
            // Text styles stop at a table, except that its color comes
            // from the body however deep the table is.
            style.text.reset();
            style.ua.align = Initial;
            if let Some(color) = page {
                style.color = Value(Color::Rgba(color));
            }
        }
        "form" => style.dimensions.space_after(1.),
        "blockquote" | "dl" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "listing" | "ol" | "p"
        | "dir" | "menu" | "plaintext" | "pre" | "ul" | "xmp" => {
            let Some((parent, _)) = element(doc, owner) else {
                return;
            };
            let cell = matches!(parent, "td" | "th");
            if !cell && parent != "body" {
                return;
            }
            let siblings = owner
                .and_then(|id| doc.get(id))
                .map_or(&[][..], |n| &n.children);
            let first = alone(doc, siblings.iter(), id);
            let last = cell && alone(doc, siblings.iter().rev(), id);
            let blank = (first || last) && empty(doc, id);
            style.dimensions.drop_margin([
                first || last && blank,
                first && blank || last && name == "p",
            ]);
        }
        _ => {}
    }
}

/// Whether `id` comes first among its siblings that show anything.
fn alone<'a>(doc: &Document, siblings: impl Iterator<Item = &'a NodeId>, id: NodeId) -> bool {
    siblings
        .take(NEIGHBORS)
        .find(|&&sibling| sibling == id || substantial(doc, sibling))
        == Some(&id)
}

/// Whether a list, and before it any list item, surrounds an element.
fn surroundings(doc: &Document, mut id: Option<NodeId>) -> (bool, bool) {
    let mut item = false;
    // Almost every item finds its list at the first step.
    while let Some((name, _)) = element(doc, id) {
        if matches!(name, "ol" | "ul" | "dir" | "menu") {
            return (true, item);
        }
        item |= name == "li";
        id = id.and_then(|id| doc.get(id)?.parent);
    }
    (false, item)
}

fn substantial(doc: &Document, id: NodeId) -> bool {
    match doc.get(id).map(|node| &node.kind) {
        Some(NodeKind::Text(text)) => !text.bytes().all(|b| b.is_ascii_whitespace()),
        Some(kind) => kind.nests(),
        None => false,
    }
}

fn empty(doc: &Document, id: NodeId) -> bool {
    doc.get(id).is_some_and(|node| {
        node.children.len() <= NEIGHBORS && !node.children.iter().any(|&id| substantial(doc, id))
    })
}
