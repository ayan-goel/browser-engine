//! Content Security Policy for the three things a page can load here: a
//! sheet, an image and an inline style. CSP Level 3, enforced policies only.
//! Other directives govern scripts, frames, forms and connections, none of
//! which exist in this browser, so there is nothing for them to allow.
mod source;

use crate::{Origin, Subresource, Url};

const STYLE: [&str; 3] = ["style-src-elem", "style-src", "default-src"];
const ATTRIBUTE: [&str; 3] = ["style-src-attr", "style-src", "default-src"];
const IMAGE: [&str; 2] = ["img-src", "default-src"];
const SANDBOX: &str = "sandbox";

/// Every policy of one document. A load must satisfy each of them, so
/// adding a policy can only take permissions away.
#[derive(Clone, Debug, Default)]
pub struct Policies(Vec<Policy>);

#[derive(Clone, Debug, Default)]
struct Policy {
    directives: Vec<(String, Vec<String>)>,
}

impl Policy {
    fn parse(text: &str) -> Self {
        let mut policy = Self::default();
        for token in text.split(';') {
            let mut words = token.split_ascii_whitespace();
            let Some(name) = words.next().filter(|_| token.is_ascii()) else {
                continue;
            };
            let name = name.to_ascii_lowercase();
            // INVARIANT: The first occurrence wins, including over a later
            // and stricter one. Merging two would invent a third policy.
            if (STYLE.contains(&&*name)
                || ATTRIBUTE.contains(&&*name)
                || IMAGE.contains(&&*name)
                || name == SANDBOX)
                && policy.get(&name).is_none()
            {
                policy
                    .directives
                    .push((name, words.map(Into::into).collect()));
            }
        }
        policy
    }

    fn get(&self, name: &str) -> Option<&[String]> {
        self.directives
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| &value[..])
    }

    /// The most specific directive present decides alone. A fallback never
    /// adds to it, so `img-src 'none'` holds under `default-src *`.
    fn effective(&self, names: &[&str]) -> Option<&[String]> {
        names.iter().find_map(|name| self.get(name))
    }
}

impl Policies {
    /// One header field. Commas separate policies, as if sent separately.
    pub fn add_header(&mut self, value: &str) {
        self.0.extend(value.split(',').map(Policy::parse));
    }

    /// Check every hop before its lookup. After a redirect the path of a
    /// source no longer counts, so a policy cannot probe where a URL leads.
    pub fn permits(
        &self,
        kind: Subresource,
        target: &Url,
        document: &Origin,
        redirected: bool,
    ) -> bool {
        let names = match kind {
            Subresource::Style => &STYLE[..],
            Subresource::Image => &IMAGE[..],
        };
        self.0.iter().all(|policy| {
            policy
                .effective(names)
                .is_none_or(|list| source::matches(list, target, document, redirected))
        })
    }

    /// A bit set by one policy stays set across every later policy.
    pub fn style_blocks(&self) -> u8 {
        self.0.iter().fold(0, |blocks, policy| {
            let blocked = |names: &[&str]| {
                policy
                    .effective(names)
                    .is_some_and(|list| !source::all_inline(list))
            };
            blocks | u8::from(blocked(&STYLE)) | (u8::from(blocked(&ATTRIBUTE)) << 1)
        })
    }

    /// A sandbox without `allow-same-origin` gives the document an origin
    /// that equals no other, not even its own server's.
    pub(crate) fn opaque(&self) -> bool {
        self.0
            .iter()
            .filter_map(|policy| policy.get(SANDBOX))
            .any(|flags| {
                !flags
                    .iter()
                    .any(|flag| flag.eq_ignore_ascii_case("allow-same-origin"))
            })
    }
}
