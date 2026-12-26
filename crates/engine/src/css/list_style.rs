//! Marker type and position, their HTML defaults and legacy attributes.
//! Layout reads both only on list items, but every element inherits them.
use super::{
    Computed,
    declaration::{
        Choice::{self, *},
        Specified,
    },
    lengths::BoxUnits,
    token::{
        Token::{self, EscapedName, Name, Space},
        escaped,
    },
};
use std::collections::BTreeMap;

type Attributes = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListStyleType {
    Disc,
    Circle,
    Square,
    Decimal,
    LowerAlpha,
    UpperAlpha,
    LowerRoman,
    UpperRoman,
    None,
}

impl ListStyleType {
    fn named(word: &str) -> Option<Self> {
        [
            ("disc", Self::Disc),
            ("circle", Self::Circle),
            ("square", Self::Square),
            ("decimal", Self::Decimal),
            ("lower-alpha", Self::LowerAlpha),
            ("lower-latin", Self::LowerAlpha),
            ("upper-alpha", Self::UpperAlpha),
            ("upper-latin", Self::UpperAlpha),
            ("lower-roman", Self::LowerRoman),
            ("upper-roman", Self::UpperRoman),
            ("none", Self::None),
        ]
        .into_iter()
        .find_map(|(name, kind)| escaped::matches(word, name).then_some(kind))
    }

    /// The `type` attribute. Its letters are the only values with a case.
    fn attribute(name: &str, value: &str) -> Option<Self> {
        let bullets = [
            ("none", Self::None),
            ("disc", Self::Disc),
            ("circle", Self::Circle),
            ("square", Self::Square),
        ];
        let numbers = match value {
            "1" => Some(Self::Decimal),
            "a" => Some(Self::LowerAlpha),
            "A" => Some(Self::UpperAlpha),
            "i" => Some(Self::LowerRoman),
            "I" => Some(Self::UpperRoman),
            _ => None,
        };
        numbers.filter(|_| name != "ul").or_else(|| {
            bullets
                .into_iter()
                .filter(|_| name != "ol")
                .find_map(|(word, kind)| value.eq_ignore_ascii_case(word).then_some(kind))
        })
    }
}

/// Cascade slots of the two longhands.
#[derive(Clone, Copy)]
pub(super) struct Draft {
    kind: Choice<ListStyleType>,
    inside: Choice<bool>,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            kind: Inherit,
            inside: Inherit,
        }
    }
}

/// None rolls back to the UA value.
type Declared<T> = Option<Choice<T>>;

#[derive(Clone, Copy)]
pub(super) enum Property {
    Kind(Declared<ListStyleType>),
    Position(Declared<bool>),
    Both(Declared<ListStyleType>, Declared<bool>),
}

fn global<T>(tokens: &[Token<'_>]) -> Option<Declared<T>> {
    let [Name(word) | EscapedName(word)] = tokens else {
        return None;
    };
    let is = |name| escaped::matches(word, name);
    if is("revert") || is("revert-layer") {
        return Some(None);
    }
    if is("inherit") || is("unset") {
        return Some(Some(Inherit));
    }
    is("initial").then_some(Some(Initial))
}

fn position(word: &str) -> Option<bool> {
    if escaped::matches(word, "inside") {
        return Some(true);
    }
    escaped::matches(word, "outside").then_some(false)
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        let word = match tokens {
            [Name(word) | EscapedName(word)] => Some(*word),
            _ => None,
        };
        Some(match name {
            "list-style-type" => Self::Kind(match global(tokens) {
                Some(value) => value,
                None => Some(Value(ListStyleType::named(word?)?)),
            }),
            "list-style-position" => Self::Position(match global(tokens) {
                Some(value) => value,
                None => Some(Value(position(word?)?)),
            }),
            "list-style" => Self::shorthand(tokens)?,
            _ => return None,
        })
    }

    fn shorthand(tokens: &[Token<'_>]) -> Option<Self> {
        if let Some(value) = global(tokens) {
            return Some(Self::Both(value, global(tokens)?));
        }
        let mut kind = None;
        let mut inside = None;
        // `none` can also stand for the absent image. One may accompany a
        // type, and two are the type and the image.
        let mut nones = 0;
        for token in tokens {
            let word = match token {
                Space => continue,
                Name(word) | EscapedName(word) => word,
                // Marker images need a loader that styles do not have.
                _ => return None,
            };
            if let Some(value) = position(word) {
                if inside.replace(value).is_some() {
                    return None;
                }
            } else {
                match ListStyleType::named(word)? {
                    ListStyleType::None => nones += 1,
                    value if kind.replace(value).is_some() => return None,
                    _ => {}
                }
            }
        }
        if nones + usize::from(kind.is_some()) > 2 {
            return None;
        }
        let kind = kind.or((nones > 0).then_some(ListStyleType::None));
        Some(Self::Both(
            Some(kind.map_or(Initial, Value)),
            Some(inside.map_or(Initial, Value)),
        ))
    }

    pub fn apply(self, style: &mut Specified) {
        let ua = style.ua.list;
        let list = &mut style.list;
        match self {
            Self::Kind(kind) => list.kind = kind.unwrap_or(ua.kind),
            Self::Position(inside) => list.inside = inside.unwrap_or(ua.inside),
            Self::Both(kind, inside) => {
                list.kind = kind.unwrap_or(ua.kind);
                list.inside = inside.unwrap_or(ua.inside);
            }
        }
    }
}

/// `depth` counts the lists around this one, up to two.
pub(super) fn defaults(name: &str, depth: usize, attributes: &Attributes, style: &mut Specified) {
    style.ua.list.kind = Value(match (name, depth) {
        ("ol", _) => ListStyleType::Decimal,
        (_, 0) => ListStyleType::Disc,
        (_, 1) => ListStyleType::Circle,
        _ => ListStyleType::Square,
    });
    style.list = style.ua.list;
    hint(name, attributes, style);
}

pub(super) fn hint(name: &str, attributes: &Attributes, style: &mut Specified) {
    if matches!(name, "ol" | "ul" | "li")
        && let Some(kind) = attributes
            .get("type")
            .and_then(|value| ListStyleType::attribute(name, value))
    {
        style.list.kind = Value(kind);
    }
}

/// Quirk: an item outside every list keeps its marker in the text, where
/// no list indentation leaves room for it. A list inside such an item
/// returns to hanging markers.
pub(super) fn loose(style: &mut Specified, inside: bool) {
    style.ua.list.inside = Value(inside);
    style.list.inside = Value(inside);
}

impl Draft {
    pub fn kind(self, parent: &Computed) -> ListStyleType {
        self.kind
            .resolve(ListStyleType::Disc, parent.list_style_type, |v| v)
    }

    /// Call after the dimensions, which replace the packed tags.
    pub fn store(self, parent: &Computed, output: &mut Computed) {
        if self.inside.resolve(false, parent.list_inside(), |v| v) {
            output.geometry_mut().units.axes |= BoxUnits::INSIDE;
        }
    }
}

impl Computed {
    /// Whether a marker joins the item's text instead of hanging beside it.
    pub fn list_inside(&self) -> bool {
        self.geometry().units.axes & BoxUnits::INSIDE != 0
    }
}
