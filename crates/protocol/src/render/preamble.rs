//! What a public document declares about its own references. The host knows
//! the address and decides every load, so nothing here can grant one.
use engine::html::{Document, NodeId, NodeKind};
use resources::{Policies, Subresource, Url};
use std::collections::BTreeMap;

/// Stands in for the address the sealed renderer never learns. A reference
/// that stays on it is handed back relative to the document's own origin.
const UNKNOWN: &str = "https://document.invalid/";

#[derive(Default)]
pub(super) struct Preamble {
    base: Option<Url>,
    based: bool,
    policies: Policies,
    /// Summaries that open or close a section, by its place in the page.
    pub sections: Vec<(NodeId, usize)>,
    /// Linked sheets by name, with what the page says each one has to be.
    described: Vec<(String, String)>,
}

impl Preamble {
    /// Note the sheets that the page describes. A base can follow them.
    pub fn describe(&mut self, doc: &Document) {
        let mut stack = vec![doc.root()];
        while let Some(node) = stack.pop().and_then(|id| doc.get(id)) {
            if let NodeKind::Element { name, attributes } = &node.kind
                && name == "link"
                && let (Some(href), Some(text)) =
                    (attributes.get("href"), attributes.get("integrity"))
            {
                self.described.push((self.name(href), text.clone()));
            }
            stack.extend(&node.children);
        }
    }

    /// Whether this file may stand for the sheet that the page names.
    pub fn accepts(&self, name: &str, file: &str) -> bool {
        let mut described = self.described.iter().filter(|(known, _)| known == name);
        described.all(|(_, text)| engine::css::integrity_holds(text, file))
    }

    pub fn read(doc: &Document) -> Self {
        let mut found = Self::default();
        let mut stack = vec![doc.root()];
        while let Some(node) = stack.pop().and_then(|id| doc.get(id)) {
            if let NodeKind::Element { name, attributes } = &node.kind {
                match name.as_str() {
                    // The first base with an address wins (HTML §4.2.3).
                    "base" if !found.based && attributes.contains_key("href") => {
                        found.based = true;
                        found.base = base(attributes);
                    }
                    "meta" => found.policies(attributes),
                    // Neither has an effect inside the page's content.
                    "body" => continue,
                    _ => {}
                }
            }
            stack.extend(node.children.iter().rev());
        }
        found
    }

    /// INVARIANT: A policy in the page only removes permissions. No header
    /// effect besides this one exists, so a refresh never leaves the page.
    fn policies(&mut self, attributes: &BTreeMap<String, String>) {
        let pragma = attributes.get("http-equiv").map(|v| v.trim_ascii());
        if pragma.is_some_and(|v| v.eq_ignore_ascii_case("content-security-policy"))
            && let Some(policy) = attributes.get("content")
        {
            self.policies.add_header(policy);
        }
    }

    pub fn style_blocks(&self) -> u8 {
        self.policies.style_blocks()
    }

    /// The reference as the host should resolve it, in one spelling for the
    /// scan and the raster.
    pub fn name(&self, reference: &str) -> String {
        let mut text: String = reference.trim_ascii().into();
        text.retain(|c| !matches!(c, '\t' | '\n' | '\r'));
        let Some(base) = self.base.as_ref().filter(|_| !text.starts_with('#')) else {
            return text;
        };
        match base.join_web(&text) {
            Ok(url) => url
                .as_str()
                .strip_prefix(UNKNOWN.trim_end_matches('/'))
                .map_or_else(|| url.as_str().into(), Into::into),
            Err(_) => text,
        }
    }

    /// Whether the page's own policy allows the load. A full address on the
    /// document's own origin cannot be recognized here and counts as another.
    pub fn permits(&self, kind: Subresource, name: &str) -> bool {
        let page = Url::parse(UNKNOWN).expect("a fixed valid address");
        page.join_web(name)
            .is_ok_and(|url| self.policies.permits(kind, &url, page.origin(), false))
    }
}

fn base(attributes: &BTreeMap<String, String>) -> Option<Url> {
    let href = attributes.get("href")?.trim_ascii();
    // A path without a leading slash depends on the hidden address.
    let absolute = href.starts_with('/') || href.contains("://");
    absolute
        .then(|| Url::parse(UNKNOWN).ok()?.join_web(href).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(html: &str) -> Preamble {
        Preamble::read(&engine::html::parse([html.as_bytes()], None).unwrap())
    }

    #[test]
    fn a_base_changes_names_without_revealing_the_stand_in() {
        let none = read("<title>x</title><p><base href=/late/>");
        assert_eq!(none.name(" a\n/b.png "), "a/b.png");
        for (href, name, expected) in [
            ("/docs/", "a.png", "/docs/a.png"),
            ("/docs/", "../b?c=1", "/b?c=1"),
            ("https://cdn.test/v1/", "a.css", "https://cdn.test/v1/a.css"),
            (
                "https://cdn.test/v1/",
                "http://b.test/x",
                "https://b.test/x",
            ),
            ("//cdn.test/", "a", "https://cdn.test/a"),
            ("sub/", "a", "a"),
            ("/docs/", "#top", "#top"),
            ("/docs/", "mailto:a@b.test", "mailto:a@b.test"),
        ] {
            let page = read(&format!("<base href='{href}'><base href=/second/>"));
            assert_eq!(page.name(name), expected, "{href} {name}");
        }
    }

    #[test]
    fn a_meta_policy_only_removes_loads_and_no_other_pragma_acts() {
        let open = read("<meta http-equiv=refresh content='0;url=/x'><meta http-equiv=x>");
        assert!(open.permits(Subresource::Image, "https://a.test/x"));
        assert_eq!(open.style_blocks(), 0);
        let tight = read(
            "<meta http-equiv=Content-Security-Policy content=\"img-src 'self'; style-src https:\">",
        );
        assert!(tight.permits(Subresource::Image, "x.png"));
        assert!(!tight.permits(Subresource::Image, "https://a.test/x.png"));
        assert!(tight.permits(Subresource::Style, "https://a.test/x.css"));
        assert_eq!(tight.style_blocks(), 3);
    }
}
