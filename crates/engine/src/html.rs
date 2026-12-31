mod control;
mod decode;
mod dom;
mod quirks;
mod references;
#[cfg(test)]
mod tests;
mod token;
mod tree;

pub(crate) use control::Control;
pub use dom::{Document, EditError, Node, NodeId, NodeKind};
pub(crate) use dom::{Insertion, Overlay};
pub use quirks::Quirks;
pub use token::inline::inline_document;

const MAX_DEPTH: usize = 256;
const MAX_ATTRIBUTES: usize = 256;
// A whole page can be one run of text or one script.
const MAX_TOKEN: usize = 2 << 20;

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    UnsupportedEncoding,
    Limit(&'static str),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedEncoding => f.write_str("This reader supports UTF-8 documents only."),
            Self::Limit(limit) => write!(f, "HTML resource limit exceeded ({limit})."),
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse<'a>(
    chunks: impl IntoIterator<Item = &'a [u8]>,
    charset: Option<&str>,
) -> Result<Document, ParseError> {
    let decoded = decode::decode(chunks, charset)?;
    tree::build(token::Tokens::new(&decoded))
}
