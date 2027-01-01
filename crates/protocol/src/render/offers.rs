//! `picture`: sets of addresses for one image, HTML §4.8.1.
use engine::css;
use engine::html::{Document, NodeId, NodeKind};
use std::borrow::Cow;
use std::collections::BTreeMap;

type Attributes = BTreeMap<String, String>;

/// What an image element may show: the offers for this window in order, and
/// those for other windows, one of which a resized page may have fetched.
pub(super) fn of<'d>(
    doc: &'d Document,
    id: NodeId,
    own: &'d Attributes,
    view: (f64, f64),
) -> [Vec<Cow<'d, Attributes>>; 2] {
    let element = |id: NodeId| match &doc.get(id)?.kind {
        NodeKind::Element { name, attributes } => Some((name.as_str(), attributes)),
        _ => None,
    };
    let parent = doc.get(id).and_then(|node| node.parent);
    let Some(parent) = parent.filter(|id| matches!(element(*id), Some(("picture", _)))) else {
        return [vec![Cow::Borrowed(own)], vec![]];
    };
    let (mut fitting, mut others) = (vec![], vec![]);
    let siblings = doc.get(parent).map_or(&[][..], |node| &node.children);
    for (name, source) in siblings
        .iter()
        .take_while(|i| **i != id)
        .filter_map(|i| element(*i))
    {
        // Only an address in the page itself counts. Scripts fill the rest.
        let named = source
            .get("srcset")
            .is_some_and(|set| !set.trim_ascii().is_empty());
        if name != "source" || !named || !readable(source) {
            continue;
        }
        let mut offer = own.clone();
        for name in ["srcset", "sizes"] {
            match source.get(name) {
                Some(value) => offer.insert(name.into(), value.clone()),
                None => offer.remove(name),
            };
        }
        // The plain address belongs to the element's own offer.
        offer.remove("src");
        let holds = source
            .get("media")
            .is_none_or(|query| css::media_holds(query, view));
        if holds && fitting.is_empty() {
            fitting.push(Cow::Owned(offer));
        } else {
            others.push(Cow::Owned(offer));
        }
    }
    fitting.push(Cow::Borrowed(own));
    [fitting, others]
}

fn readable(source: &Attributes) -> bool {
    source.get("type").is_none_or(|kind| {
        matches!(
            kind.trim_ascii().to_ascii_lowercase().as_str(),
            "" | "image/webp"
                | "image/jpeg"
                | "image/jpg"
                | "image/png"
                | "image/gif"
                | "image/svg+xml"
        )
    })
}

#[cfg(test)]
#[test]
fn the_first_source_that_fits_replaces_the_set_of_its_image() {
    let html = b"<picture><source type=image/avif srcset=a.avif><source media='(max-width:500px)' \
        srcset=small.webp><source srcset=' '><source srcset='wide.webp 2x' type=image/webp>\
        <img src=plain.jpg srcset=own.jpg sizes=9px><source srcset=late.webp></picture><img src=lone.jpg>";
    let doc = engine::html::parse([&html[..]], None).unwrap();
    let mut images = vec![];
    let mut stack = vec![doc.root()];
    while let Some(id) = stack.pop() {
        let node = doc.get(id).unwrap();
        stack.extend(node.children.iter().rev());
        if let NodeKind::Element { name, attributes } = &node.kind
            && name == "img"
        {
            images.push((id, attributes));
        }
    }
    let sets = |index: usize, width| {
        let (id, own) = images[index];
        let offers = of(&doc, id, own, (width, 600.));
        let set = |offer: &Cow<'_, Attributes>| {
            let name = if offer.contains_key("src") {
                "src"
            } else {
                "srcset"
            };
            offer[name].clone()
        };
        offers.iter().flatten().map(set).collect::<Vec<_>>()
    };
    assert_eq!(sets(0, 400.), ["small.webp", "plain.jpg", "wide.webp 2x"]);
    assert_eq!(sets(0, 800.), ["wide.webp 2x", "plain.jpg", "small.webp"]);
    assert_eq!(sets(1, 800.), ["lone.jpg"]);
}
