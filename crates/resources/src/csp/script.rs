//! One enforced policy for classic inline elements. Retain no script
//! source lists, nonces or hashes after deciding this restriction.
use std::str::SplitAsciiWhitespace;

#[derive(Default)]
pub(super) struct Check {
    element: Option<bool>,
    script: Option<bool>,
    fallback: Option<bool>,
    unsupported: bool,
}

impl Check {
    pub fn observe(&mut self, name: &str, words: SplitAsciiWhitespace<'_>) {
        let slot = match name {
            "script-src-elem" => &mut self.element,
            "script-src" => &mut self.script,
            "default-src" => &mut self.fallback,
            // These have no bearing on an inline element. Their other
            // restrictions still apply to the corresponding resources.
            "style-src" | "style-src-attr" | "style-src-elem" | "img-src" | "script-src-attr" => {
                return;
            }
            // INVARIANT: no script candidate under sandbox, Trusted Types
            // or any directive whose effects we have not reviewed.
            _ => {
                self.unsupported = true;
                return;
            }
        };
        // The first occurrence in a policy wins, even for an empty list.
        slot.get_or_insert_with(|| unrestricted(words));
    }

    pub fn blocked(self) -> bool {
        self.unsupported
            || !self
                .element
                .or(self.script)
                .or(self.fallback)
                .unwrap_or(true)
    }
}

fn unrestricted(words: SplitAsciiWhitespace<'_>) -> bool {
    let mut inline = false;
    for word in words {
        if word.eq_ignore_ascii_case("'unsafe-inline'") {
            inline = true;
        } else if !word.eq_ignore_ascii_case("'self'") {
            // Nonces, hashes and strict-dynamic can invalidate the inline
            // fallback. Refuse every unreviewed combination as a unit.
            return false;
        }
    }
    inline
}
