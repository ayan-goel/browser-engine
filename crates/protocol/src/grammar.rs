//! What one packet may name and weigh. Fixture packets keep the small, local
//! subset they were reviewed with. Public pages use the document's spelling.
use crate::raster;
use resources::page;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Grammar {
    Fixture,
    Page,
}

impl Grammar {
    /// Everything after the header of a request.
    pub(crate) const fn packet(self) -> usize {
        match self {
            Self::Fixture => 1 << 20,
            // The names and lengths travel beside the bodies.
            Self::Page => page::PACKET + page::HTML,
        }
    }

    pub(crate) const fn sheet(self) -> usize {
        match self {
            Self::Fixture => 64 * 1024,
            Self::Page => page::SHEET,
        }
    }

    pub(crate) const fn names(self) -> usize {
        match self {
            Self::Fixture => 64,
            Self::Page => 128,
        }
    }

    pub(crate) const fn name(self) -> usize {
        match self {
            Self::Fixture => 256,
            Self::Page => page::NAME,
        }
    }

    pub(crate) const fn name_bytes(self) -> usize {
        (2 + self.name()) * self.names()
    }

    pub(crate) const fn hits(self) -> usize {
        match self {
            Self::Fixture => 1024,
            Self::Page => 4096,
        }
    }

    pub(crate) const fn hit_bytes(self) -> usize {
        match self {
            Self::Fixture => 64 * 1024,
            Self::Page => 512 * 1024,
        }
    }

    /// Whether a sheet or image may be asked for by this name.
    ///
    /// INVARIANT: A name is a request to consider, never a permission. The
    /// session and the broker each resolve it and apply every destination
    /// rule. Here it only has to be one bounded line of text.
    pub(crate) fn names_resource(self, name: &str) -> bool {
        name.len() <= self.name()
            && match self {
                Self::Fixture => raster::resource_name(name),
                Self::Page => !name.starts_with('#') && web_reference(name),
            }
    }

    /// Whether a click may report this reference.
    pub(crate) fn names_target(self, value: &str) -> bool {
        match self {
            Self::Fixture => raster::local_target(value),
            Self::Page => {
                value.len() <= self.name()
                    && (crate::search_target(value).is_some()
                        || crate::section_target(value).is_some()
                        || crate::press_target(value).is_some()
                        || web_reference(value))
            }
        }
    }
}

/// A relative reference or one with a web scheme. Mail, scripts and inline
/// data have no destination that this browser opens.
fn web_reference(text: &str) -> bool {
    if text.is_empty() || text.chars().any(char::is_control) || text.trim() != text {
        return false;
    }
    let head = text.split(['/', '?', '#']).next().unwrap_or_default();
    head.split_once(':').is_none_or(|(scheme, _)| {
        scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http")
    })
}

#[test]
fn page_names_are_one_line_with_a_web_scheme_at_most() {
    let good = [
        "a.css",
        "../a b.png",
        "/w/load.php?a=b|c",
        "//cdn.test/x,y.png",
        "http://b.test/é",
        "a/b:c",
        "?x=1",
    ];
    for name in good {
        assert!(Grammar::Page.names_resource(name), "{name}");
        assert!(Grammar::Page.names_target(name), "{name}");
    }
    for name in [
        "",
        " a",
        "a\nb",
        "a\u{1f}b",
        "data:x",
        "JavaScript:x",
        "mailto:a@b.test",
    ] {
        assert!(!Grammar::Page.names_resource(name), "{name:?}");
        assert!(!Grammar::Page.names_target(name), "{name:?}");
    }
    assert!(Grammar::Page.names_target("#top") && !Grammar::Page.names_resource("#top"));
    let long = "a".repeat(page::NAME);
    assert!(Grammar::Page.names_resource(&long));
    assert!(!Grammar::Page.names_resource(&(long + "a")));
}
