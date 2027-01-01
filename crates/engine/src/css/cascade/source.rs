//! Which sheets a document names, for the scans and the cascade alike.
use super::{import, media};
use crate::css::{InlinePolicy, Linked, View, integrity, token::stylesheet};
use crate::html::{Document, NodeId, NodeKind};

/// One place in the document that supplies rules.
pub(super) enum Source<'a> {
    Inline(&'a str),
    /// A reference and what its sheet has to be, if the page says so.
    Linked(&'a str, Option<&'a str>),
}

impl<'a> Source<'a> {
    /// The rules to read, or nothing for a sheet that is missing or is not
    /// the one that the page described.
    pub fn text(&self, linked: Linked<'_, 'a>) -> Option<&'a str> {
        match *self {
            Self::Inline(css) => Some(css),
            Self::Linked(href, wanted) => {
                linked(href).filter(|css| wanted.is_none_or(|text| integrity::holds(text, css)))
            }
        }
    }
}

/// The sheets that apply to this view, in document order. Discovery and
/// paint share this answer, so a page never fetches one it will not read.
pub(super) fn sources<'a>(
    doc: &'a Document,
    elements: &[NodeId],
    policy: InlinePolicy,
    view: Option<View>,
) -> Vec<Source<'a>> {
    let mut found = Vec::new();
    for &id in elements {
        let node = doc.get(id).unwrap();
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        if !matches!(name.as_str(), "style" | "link")
            || attributes
                .get("type")
                .is_some_and(|s| !s.is_empty() && !s.trim().eq_ignore_ascii_case("text/css"))
        {
            continue;
        }
        let wanted = attributes.get("media").is_none_or(|query| {
            // Without a view, only a query that no width can fail holds.
            let any = View {
                width: 0.,
                height: None,
            };
            media::matches(&stylesheet(query), view.unwrap_or(any))
        });
        if !wanted {
            continue;
        }
        if name == "style" && !policy.block_elements {
            for child in &node.children {
                if let NodeKind::Text(css) = &doc.get(*child).unwrap().kind {
                    found.push(Source::Inline(css));
                }
            }
        } else if name == "link"
            && !attributes.contains_key("disabled")
            && let (Some(rel), Some(href)) = (attributes.get("rel"), attributes.get("href"))
        {
            let has = |word| {
                rel.split_ascii_whitespace()
                    .any(|s| s.eq_ignore_ascii_case(word))
            };
            let described = attributes.get("integrity").map(String::as_str);
            let check = described.filter(|_| !policy.sheets_checked);
            // Nobody has to fetch a sheet that could never match.
            if has("stylesheet") && !has("alternate") && described.is_none_or(integrity::possible) {
                found.push(Source::Linked(href, check));
            }
        }
    }
    found
}

/// References of the sheets that this view needs. Those that other sheets
/// import are known only once `linked` has these.
pub(in crate::css) fn references<'a>(
    doc: &'a Document,
    elements: &[NodeId],
    policy: InlinePolicy,
    view: Option<View>,
    linked: Option<Linked<'_, 'a>>,
) -> Vec<&'a str> {
    let mut found = Vec::new();
    let sources = sources(doc, elements, policy, view);
    for source in &sources {
        if let Source::Linked(href, _) = source {
            found.push(*href);
        }
    }
    let Some(linked) = linked else {
        return found;
    };
    for source in sources {
        if let Some(css) = source.text(linked) {
            import::follow(css, linked, view, 1, &mut found);
        }
    }
    found
}
