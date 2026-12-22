mod decode;
mod dom;
mod references;
#[cfg(test)]
mod tests;
mod token;
mod tree;

pub use dom::{Document, Node, NodeId, NodeKind};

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
