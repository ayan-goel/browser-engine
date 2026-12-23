use super::{
    Token::{self, *},
    font_shorthand::reserved_family_name,
    trim,
};
use crate::layout::Font;
use std::collections::BTreeMap;

mod descriptors;

const MAX_ALIASES: usize = 64;
const MAX_NAME: usize = 128;

#[derive(Clone, Copy)]
pub(in crate::css) struct Face {
    mono: bool,
    bold: bool,
    italic: bool,
}

type Slots = [Option<Face>; 4];

#[derive(Clone, Copy, Default)]
pub(in crate::css) enum Family {
    #[default]
    Serif,
    Mono,
    Alias(Slots),
}

// Descendants inherit the requested traits even when a different
// physical face supplied the parent's metrics.
#[derive(Clone, Copy, Default)]
pub(in crate::css) struct Request {
    pub(super) family: Family,
    pub(super) bold: bool,
    pub(super) italic: bool,
}

fn slot(bold: bool, italic: bool) -> usize {
    usize::from(italic) * 2 + usize::from(bold)
}

impl Family {
    fn named(name: &str) -> Option<Self> {
        match name {
            "serif" | "georgia" => Some(Self::Serif),
            "monospace" | "menlo" => Some(Self::Mono),
            _ => None,
        }
    }
}

impl Request {
    pub(super) fn select(self, size: f64) -> Font {
        let Self {
            family,
            bold,
            italic,
        } = self;
        let face = match family {
            Family::Serif | Family::Mono => Face {
                mono: matches!(family, Family::Mono),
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
            mono: face.mono,
            bold: face.bold,
            italic: face.italic,
        }
    }
}

#[derive(Default)]
pub(in crate::css) struct Faces(BTreeMap<String, Slots>);

impl Faces {
    pub(in crate::css) fn register(&mut self, body: &str) {
        let Some((name, index, face)) = descriptors::parse(body) else {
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
        let mut selected = None;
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
                selected =
                    Family::named(&name).or_else(|| self.0.get(&name).copied().map(Family::Alias));
            }
        }
        selected
    }
}

fn alias(tokens: &[Token<'_>]) -> Option<String> {
    match tokens {
        [Quoted(name)]
            if !name.trim().is_empty() && name.len() <= MAX_NAME && !name.contains('\\') =>
        {
            Some(name.to_ascii_lowercase())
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
            Some(name)
        }
        _ => None,
    }
}
