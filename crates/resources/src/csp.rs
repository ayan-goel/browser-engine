//! Enforced CSP for static resources and the separate header check for
//! inline script candidates. The latter cannot authorize execution.
mod script;
mod source;

use crate::{Origin, Subresource, Url};

const STYLE: [&str; 3] = ["style-src-elem", "style-src", "default-src"];
const ATTRIBUTE: [&str; 3] = ["style-src-attr", "style-src", "default-src"];
const IMAGE: [&str; 2] = ["img-src", "default-src"];
const SCRIPT: [&str; 3] = ["script-src-elem", "script-src", "default-src"];
const CONNECT: [&str; 2] = ["connect-src", "default-src"];
const SANDBOX: &str = "sandbox";
/// Scripts here have no typed sinks, so a page that requires them gets none.
const TYPED: &str = "require-trusted-types-for";

/// Every policy of one document. A load must satisfy each of them, so
/// adding a policy can only take permissions away.
#[derive(Clone, Debug, Default)]
pub struct Policies(Vec<Policy>);

#[derive(Clone, Debug, Default)]
struct Policy {
    search_blocked: bool,
    script_blocked: bool,
    directives: Vec<(String, Vec<String>)>,
}

impl Policy {
    fn parse(text: &str) -> Self {
        let mut policy = Self::default();
        let mut scripts = script::Check::default();
        for token in text.split(';') {
            let mut words = token.split_ascii_whitespace();
            let Some(name) = words.next().filter(|_| token.is_ascii()) else {
                continue;
            };
            let name = name.to_ascii_lowercase();
            // A restricted form may require a specific recipient even
            // after a redirect. Decline it until that check spans every hop.
            policy.search_blocked |= name == "form-action" || name == SANDBOX;
            scripts.observe(&name, words.clone());
            // INVARIANT: The first occurrence wins, including over a later
            // and stricter one. Merging two would invent a third policy.
            if (STYLE.contains(&&*name)
                || ATTRIBUTE.contains(&&*name)
                || IMAGE.contains(&&*name)
                || SCRIPT.contains(&&*name)
                || CONNECT.contains(&&*name)
                || name == SANDBOX
                || name == TYPED)
                && policy.get(&name).is_none()
            {
                policy
                    .directives
                    .push((name, words.map(Into::into).collect()));
            }
        }
        // Static loads can ignore an unrecognized directive. A script
        // decision cannot infer permission from a skipped non-ASCII token.
        policy.search_blocked |= !text.is_ascii();
        policy.script_blocked = !text.is_ascii() || scripts.blocked();
        policy
    }

    fn get(&self, name: &str) -> Option<&[String]> {
        self.directives
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| &value[..])
    }

    /// A sandbox with its own origin would hide the page from its scripts.
    fn runs_scripts(&self) -> bool {
        let keeps = |list: &[String], word: &str| list.iter().any(|w| w.eq_ignore_ascii_case(word));
        self.get(TYPED).is_none()
            && self
                .get(SANDBOX)
                .is_none_or(|list| keeps(list, "allow-scripts") && keeps(list, "allow-same-origin"))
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
            Subresource::Script | Subresource::Code => &SCRIPT[..],
            Subresource::Data => &CONNECT[..],
        };
        let asked = matches!(kind, Subresource::Code | Subresource::Data);
        let scripted = asked || kind == Subresource::Script;
        // INVARIANT: What a running script asks for stays on the page's own
        // site, at every hop and whatever the page's policy would allow.
        if asked && !crate::same_site(document, target) {
            return false;
        }
        self.0.iter().all(|policy| {
            (!scripted || policy.runs_scripts())
                && policy.effective(names).is_none_or(|list| {
                    // Such a list trusts only scripts with a nonce, and the
                    // broker does not know which elements carry one.
                    !(scripted && source::strict(list))
                        && source::matches(list, target, document, redirected)
                })
        })
    }

    /// Scripts written in the page, and those in its attributes.
    pub fn permits_inline(&self) -> bool {
        self.0.iter().all(|policy| {
            policy.runs_scripts()
                && policy
                    .effective(&SCRIPT)
                    .is_none_or(|list| source::all_inline(list) && !source::strict(list))
        })
    }

    pub(crate) fn permits_search(&self) -> bool {
        !self.0.iter().any(|p| p.search_blocked)
    }

    pub(crate) fn blocks_inline_script(&self) -> bool {
        self.0.iter().any(|p| p.script_blocked)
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
}
