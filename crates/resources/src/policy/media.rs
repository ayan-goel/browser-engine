//! Types of public responses, from the declaration and the leading bytes.
use super::MediaType;

pub(super) struct Declared {
    pub essence: String,
    pub charset: Option<String>,
}

pub(super) enum Text {
    Markup,
    Plain,
}

impl Declared {
    pub fn parse(value: &str) -> Option<Self> {
        let mut parts = value.split(';');
        let essence = parts.next()?.trim_ascii().to_ascii_lowercase();
        let (kind, name) = essence.split_once('/')?;
        if kind.is_empty() || name.is_empty() {
            return None;
        }
        let charset = parts.find_map(|part| {
            let (name, value) = part.split_once('=')?;
            name.trim_ascii()
                .eq_ignore_ascii_case("charset")
                .then(|| value.trim_ascii().trim_matches(['"', '\'']).into())
        });
        Some(Self { essence, charset })
    }

    pub fn text(&self) -> Option<Text> {
        match self.essence.as_str() {
            "text/html" | "application/xhtml+xml" => Some(Text::Markup),
            "application/json" | "application/xml" | "application/javascript" => Some(Text::Plain),
            name if name.starts_with("text/") => Some(Text::Plain),
            _ => None,
        }
    }
}

/// Whether a declared type may run as a script. A page that answers with its
/// own error text must not have that text run.
pub(super) fn script(essence: &str) -> bool {
    matches!(
        essence,
        "text/javascript"
            | "application/javascript"
            | "application/x-javascript"
            | "text/x-javascript"
            | "application/ecmascript"
            | "text/ecmascript"
            | "text/javascript1.5"
    )
}

/// Data for a script, which reads it as text or not at all.
pub(super) fn data(essence: &str) -> Option<MediaType> {
    match essence {
        "application/json" => Some(MediaType::Json),
        name if name.ends_with("+json") || name == "text/json" => Some(MediaType::Json),
        name if name.starts_with("text/") || name.ends_with("xml") => Some(MediaType::Text),
        _ => None,
    }
}

/// Without a declaration, accept only bytes that visibly start a page.
pub(super) fn sniff_text(body: &[u8]) -> Option<Text> {
    let start = body.trim_ascii_start();
    let start = start.strip_prefix(b"\xef\xbb\xbf").unwrap_or(start);
    let markup = ["<!doctype", "<html", "<head", "<body", "<!--"]
        .iter()
        .any(|tag| {
            start
                .get(..tag.len())
                .is_some_and(|b| b.eq_ignore_ascii_case(tag.as_bytes()))
        });
    markup.then_some(Text::Markup)
}

/// Decoders read these bytes only inside the sealed renderer. Servers often
/// mislabel pictures, so the signature decides which decoder that is.
pub(super) fn sniff_image(body: &[u8], essence: &str) -> Option<MediaType> {
    match body {
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => Some(MediaType::Png),
        [255, 216, 255, ..] => Some(MediaType::Jpeg),
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => Some(MediaType::Gif),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some(MediaType::Webp),
        _ if essence == "image/svg+xml" => Some(MediaType::Svg),
        _ => None,
    }
}

/// A text file becomes a page holding only its own characters.
pub(super) fn plain_page(text: &str) -> String {
    let mut page = String::with_capacity(text.len() + 128);
    page.push_str(
        "<!doctype html><style>pre{white-space:pre-wrap;overflow-wrap:anywhere}</style><pre>\n",
    );
    for c in text.chars() {
        match c {
            '<' => page.push_str("&lt;"),
            '&' => page.push_str("&amp;"),
            c => page.push(c),
        }
    }
    page
}
