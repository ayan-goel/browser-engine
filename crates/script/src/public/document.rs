//! Document admission only. No script runtime, path, URL or transport.
use engine::{
    css::InlinePolicy,
    html::{self, Document},
};
use resources::broker::InlineScripts;

// No Debug output. Source text and document attributes can be private.
pub(super) struct Prepared {
    pub document: Document,
    pub scripts: Vec<String>,
    pub styles: InlinePolicy,
}

impl Prepared {
    pub fn read(bytes: &[u8], decision: InlineScripts, blocks: u8) -> Option<Self> {
        // INVARIANT: no style bit or document claim substitutes for the
        // response check. Unsupported restrictions cannot be ignored.
        if decision != InlineScripts::Candidate
            || blocks & !3 != 0
            || bytes.len() > resources::page::HTML
        {
            return None;
        }
        let (document, scripts) = html::inline_document(bytes)?;
        let styles = InlinePolicy {
            block_elements: blocks & 1 != 0,
            block_attributes: blocks & 2 != 0,
        };
        Some(Self {
            document,
            scripts,
            styles,
        })
    }
}
