//! Result links of the search provider name their destination in the query.
use crate::Url;

const WRAPPER: &str = "https://duckduckgo.com/l/?";

/// The page a wrapped result leads to, or the address unchanged.
///
/// The provider's wrapper moves on by script or a refresh. Neither runs
/// here, so opening it would show an empty page. Going straight to the
/// destination also spares a request that reports the choice.
///
/// INVARIANT: The result is an ordinary address from a page. It carries no
/// authority, and the caller applies every destination rule to it.
pub fn outbound(link: Url) -> Url {
    destination(&link).unwrap_or(link)
}

fn destination(link: &Url) -> Option<Url> {
    let query = link.document_key().strip_prefix(WRAPPER)?;
    let value = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("uddg="))?;
    let address = decode(value)?;
    let scheme = address.split_once("://")?.0;
    // A nested wrapper stays wrapped, so one click unwraps once.
    if !matches!(scheme, "https" | "http") || address.starts_with(WRAPPER) {
        return None;
    }
    Url::parse_web(&address).ok()
}

/// Strict percent decoding. A damaged value leaves the link as it was.
fn decode(value: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(value.len());
    let mut rest = value.bytes();
    while let Some(byte) = rest.next() {
        bytes.push(match byte {
            b'%' => {
                let high = char::from(rest.next()?).to_digit(16)?;
                let low = char::from(rest.next()?).to_digit(16)?;
                (high * 16 + low) as u8
            }
            b'+' => b' ',
            _ => byte,
        });
    }
    let text = String::from_utf8(bytes).ok()?;
    (!text.chars().any(char::is_control)).then_some(text)
}
