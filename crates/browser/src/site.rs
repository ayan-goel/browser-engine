use resources::Url;

pub(crate) const HOME: &str = "fixture://reader/index.html";
pub(crate) const COLOR: &str = "fixture://reader/color.html";
pub(crate) const GUIDE: &str = "fixture://reader/guide.html";

#[derive(Clone, Debug)]
pub struct Page {
    pub url: Url,
    pub html: &'static [u8],
}

impl Page {
    pub fn home() -> Self {
        Self::from_url(Url::parse(HOME).expect("valid embedded URL")).expect("bundled home")
    }

    pub fn destination(&self, target: &str) -> Result<Self, &'static str> {
        // Bound both drafts and synthetic redirects before trimming. Controls
        // must never normalize into a permitted fixture address.
        if target.len() > 4096 || target.chars().any(char::is_control) {
            return Err("Invalid reader address.");
        }
        let trimmed = target.trim_matches(' ');
        if trimmed.is_empty() {
            return Err("Invalid reader address.");
        }
        self.resolve(trimmed)
    }

    pub fn resolve(&self, target: &str) -> Result<Self, &'static str> {
        let url = self
            .url
            .join(target)
            .map_err(|_| "Invalid reader address.")?;
        Self::from_url(url)
    }

    pub fn same_document(&self, other: &Self) -> bool {
        document_key(&self.url) == document_key(&other.url)
    }

    pub fn styled(&self) -> bool {
        self.url.document_key() == COLOR
    }

    // INVARIANT: A resource can only be read in its declared role. An image
    // address cannot become a document, stylesheet or network destination.
    pub fn sheet(&self, href: &str) -> Option<&'static str> {
        match self.url.join(href).ok()?.document_key() {
            "fixture://reader/color.css" => Some(include_str!("../../../tests/fixtures/color.css")),
            _ => None,
        }
    }

    pub fn image(&self, src: &str) -> Option<&'static [u8]> {
        match self.url.join(src).ok()?.document_key() {
            "fixture://reader/pattern.png" => {
                Some(include_bytes!("../../../tests/fixtures/pattern.png"))
            }
            "fixture://reader/pattern.jpg" => {
                Some(include_bytes!("../../../tests/fixtures/pattern.jpg"))
            }
            "fixture://reader/pattern.gif" => {
                Some(include_bytes!("../../../tests/fixtures/pattern.gif"))
            }
            _ => None,
        }
    }

    fn from_url(url: Url) -> Result<Self, &'static str> {
        // INVARIANT: Only exact embedded addresses have bytes. Unknown targets
        // cannot become disk paths, network requests or implicit engine switches.
        let html: &[u8] = match document_key(&url) {
            COLOR => include_bytes!("../../../tests/fixtures/color.html"),
            HOME => include_bytes!("../../../tests/fixtures/index.html"),
            GUIDE => include_bytes!("../../../tests/fixtures/guide.html"),
            _ => return Err("Page unavailable. This reader only opens bundled pages."),
        };
        Ok(Self { url, html })
    }
}

fn document_key(url: &Url) -> &str {
    url.document_key()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_paths_and_preserves_fragment_identity() {
        let home = Page::home();
        let guide = home.resolve("./guide.html").unwrap();
        let anchor = guide.resolve("index.html#navigation").unwrap();
        assert_eq!(anchor.url.fragment(), Some("navigation"));
        assert!(anchor.same_document(&home));
        assert!(!anchor.same_document(&guide));
        assert!(guide.html.starts_with(b"<!doctype html>"));
        assert_eq!(home.resolve("#navigation").unwrap().url, anchor.url);
    }

    #[test]
    fn only_bundled_pages_are_addressable() {
        let home = Page::home();
        for input in [
            "file:///index.html",
            "https://reader/index.html",
            "//other/index.html",
            "fixture://guest@reader/index.html",
            "//reader:80/index.html",
            "about:blank",
            "index.html?q=1",
            "gone.html",
            "javascript:void(0)",
            "%2Findex.html",
        ] {
            assert!(home.resolve(input).is_err(), "{input}");
        }
    }
}
