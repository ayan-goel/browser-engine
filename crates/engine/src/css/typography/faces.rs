use super::{
    Token::{self, *},
    font_shorthand::reserved_family_name,
    trim,
};
use crate::layout::{Font, Typeface};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
};

mod descriptors;

const MAX_ALIASES: usize = 64;
const MAX_NAME: usize = 128;

#[derive(Clone, Copy)]
pub(in crate::css) struct Face {
    kind: Typeface,
    bold: bool,
    italic: bool,
}

type Slots = [Option<Face>; 4];

#[derive(Clone, Copy, Default)]
pub(in crate::css) enum Family {
    #[default]
    Serif,
    Sans,
    Mono,
    /// The one word `monospace`, whose default size is smaller.
    Monospace,
    Alias(Slots),
    /// A font that draws the name of an icon as the icon.
    Icons,
}

// Descendants inherit the requested traits even when a different
// physical face supplied the parent's metrics.
#[derive(Clone, Copy, Default)]
pub(in crate::css) struct Request {
    pub(super) family: Family,
    pub(super) bold: bool,
    pub(super) italic: bool,
    /// Whether the size comes from a length and not from the default.
    pub(super) absolute: bool,
}

impl Family {
    /// Browsers set their default size to 16 px, and to 13 px for text that
    /// asks for exactly `monospace`.
    pub(super) fn default_scale(self) -> f64 {
        if matches!(self, Self::Monospace) {
            13. / 16.
        } else {
            1.
        }
    }
}

fn slot(bold: bool, italic: bool) -> usize {
    usize::from(italic) * 2 + usize::from(bold)
}

impl Family {
    fn named(name: &str) -> Option<Self> {
        if name.starts_with("material icons") || name.starts_with("material symbols") {
            return Some(Self::Icons);
        }
        match name {
            "serif" | "georgia" | "times" | "times new roman" | "palatino" | "cambria"
            | "ui-serif" | "liberation serif" => Some(Self::Serif),
            "sans-serif" | "ui-sans-serif" | "system-ui" | "arial" | "helvetica" | "verdana"
            | "geneva" | "liberation sans" | "-apple-system" | "blinkmacsystemfont"
            | "helvetica neue" | "tahoma" | "trebuchet ms" | "lucida grande" | "segoe ui"
            | "ui-rounded" => Some(Self::Sans),
            "monospace" | "menlo" | "ui-monospace" | "courier" | "courier new" | "monaco"
            | "consolas" | "sfmono-regular" | "liberation mono" => Some(Self::Mono),
            _ => None,
        }
    }

    /// The nearest bundled face for a font that a page brings along. Its own
    /// name usually says which kind it is.
    fn resembling(name: &str) -> Self {
        let has = |words: &[&str]| words.iter().any(|word| name.contains(word));
        if has(&["mono", "code", "courier", "consol", "typewriter"]) {
            Self::Mono
        } else if has(&["sans", "grotesk", "gothic"]) {
            Self::Sans
        } else if has(&[
            "serif",
            "times",
            "georgia",
            "garamond",
            "merriweather",
            "playfair",
            "lora",
            "tiempos",
            "roman",
            "baskerville",
            "caslon",
            "bodoni",
            "didot",
            "slab",
            "charter",
            "reith-serif",
            "cheltenham",
            "newsreader",
            "literata",
            "spectral",
            "crimson",
            "fraunces",
            "domine",
        ]) {
            Self::Serif
        } else {
            Self::Sans
        }
    }
}

impl Request {
    pub(super) fn select(self, size: f64) -> Font {
        let Self {
            family,
            bold,
            italic,
            ..
        } = self;
        let face = match family {
            Family::Serif => Face {
                kind: Typeface::Serif,
                bold,
                italic,
            },
            Family::Sans | Family::Icons => Face {
                kind: Typeface::Sans,
                bold,
                italic,
            },
            Family::Mono | Family::Monospace => Face {
                kind: Typeface::Mono,
                bold,
                italic,
            },
            // Prefer the requested style even when only the other weight is
            // available. Never synthesize a trait on the selected physical face.
            Family::Alias(slots) => slots[slot(bold, italic)]
                .or(slots[slot(!bold, italic)])
                .or(slots[slot(bold, !italic)])
                .or(slots[slot(!bold, !italic)])
                .expect("only a valid source creates an alias"),
        };
        Font {
            size,
            face: face.kind,
            bold: face.bold,
            italic: face.italic,
        }
    }
}

#[derive(Default)]
pub(in crate::css) struct Faces(
    BTreeMap<String, Slots>,
    /// Quirk: whether lengths may omit `px` and colors may omit `#`. Every
    /// declaration is already read with this pass-local table at hand.
    pub(in crate::css) bool,
    /// Families that a page would download. They stand for themselves in a
    /// list instead of falling through to whatever comes after them.
    BTreeSet<String>,
);

impl Faces {
    pub(in crate::css) fn register(&mut self, body: &str) {
        let Some((name, index, face)) = descriptors::parse(body) else {
            if let Some(name) = descriptors::name(body)
                && self.2.len() < MAX_ALIASES
                && Family::named(&name).is_none()
            {
                self.2.insert(name);
            }
            return;
        };
        // Bound pass-local names independently of the sheet count. A full
        // table can still update a slot without displacing another alias.
        if Family::named(&name).is_some()
            || matches!(
                name.as_str(),
                "sans-serif"
                    | "cursive"
                    | "fantasy"
                    | "system-ui"
                    | "ui-serif"
                    | "ui-sans-serif"
                    | "ui-monospace"
                    | "ui-rounded"
                    | "emoji"
                    | "math"
                    | "fangsong"
            )
            || (self.0.len() == MAX_ALIASES && !self.0.contains_key(&name))
        {
            return;
        }
        self.0.entry(name).or_default()[index] = Some(face);
    }

    pub(super) fn family(&self, tokens: &[Token<'_>]) -> Option<Family> {
        if let [Name(word)] = trim(tokens)
            && word.eq_ignore_ascii_case("monospace")
        {
            return Some(Family::Monospace);
        }
        let mut selected = None;
        let mut brought = None;
        for part in tokens.split(|t| *t == Delim(',')) {
            let part = trim(part);
            match part {
                [Quoted(_)] => {}
                [Name(_), rest @ ..] if rest.iter().all(|v| matches!(v, Name(_) | Space)) => {}
                _ => return None,
            }
            // Validate the entire fallback list even after a hit. An
            // overlong or unsupported name cannot shadow the next family.
            if selected.is_none()
                && let Some(name) = alias(part)
            {
                selected = Family::named(&name)
                    .or_else(|| self.0.get(name.as_ref()).copied().map(Family::Alias))
                    .or_else(|| {
                        self.2
                            .contains(name.as_ref())
                            .then(|| Family::resembling(&name))
                    });
                if selected.is_none() {
                    brought.get_or_insert_with(|| Family::resembling(&name));
                }
            }
        }
        // Only names that nothing here provides. The first one still tells
        // more about the page than the default face would.
        Some(selected.or(brought).unwrap_or_default())
    }
}

fn folded(name: &str) -> Cow<'_, str> {
    if name.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(name.to_ascii_lowercase())
    } else {
        Cow::Borrowed(name)
    }
}

fn alias<'a>(tokens: &[Token<'a>]) -> Option<Cow<'a, str>> {
    match tokens {
        [Quoted(name)]
            if !name.trim().is_empty() && name.len() <= MAX_NAME && !name.contains('\\') =>
        {
            Some(folded(name))
        }
        [Name(word)] => {
            (word.len() <= MAX_NAME && !reserved_family_name(&tokens[0])).then(|| folded(word))
        }
        [Name(_), ..] => {
            let mut name = String::new();
            for token in tokens {
                if *token == Space {
                    continue;
                }
                let Name(word) = token else { return None };
                if !name.is_empty() {
                    name.push(' ');
                }
                if reserved_family_name(token) || name.len() + word.len() > MAX_NAME {
                    return None;
                }
                name.push_str(word);
            }
            name.make_ascii_lowercase();
            Some(Cow::Owned(name))
        }
        _ => None,
    }
}

#[test]
fn lowercase_family_keys_borrow_the_token() {
    // Single-token lookups need no joining buffer. Keep ownership for
    // folded and multiword aliases, including descriptor registration.
    for token in [Name("serif"), Quoted("reading face")] {
        let key = alias(&[token]).unwrap();
        assert!(matches!(key, Cow::Borrowed(_)));
    }
    assert_eq!(alias(&[Name("ReAdEr")]).unwrap(), "reader");
    assert!(alias(&[Name("inherit")]).is_none());
}
