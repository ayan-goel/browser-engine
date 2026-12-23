use super::{
    Computed, Float,
    declaration::Choice::{self, Value},
    token::{
        Token::{self, *},
        escaped, trim,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhiteSpace {
    Normal,
    Pre,
    NoWrap,
    PreLine,
    PreWrap,
    BreakSpaces,
    PreserveBreaksNoWrap,
}

impl WhiteSpace {
    pub fn collapses(self) -> bool {
        !matches!(self, Self::Pre | Self::PreWrap | Self::BreakSpaces)
    }

    pub fn wraps(self) -> bool {
        matches!(
            self,
            Self::Normal | Self::PreLine | Self::PreWrap | Self::BreakSpaces
        )
    }

    pub(crate) fn preserves_breaks(self) -> bool {
        !matches!(self, Self::Normal | Self::NoWrap)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WhiteSpaceTrim(u8);

impl WhiteSpaceTrim {
    const BEFORE: u8 = 1;
    const AFTER: u8 = 2;
    const INNER: u8 = 4;

    pub fn before(self) -> bool {
        self.0 & Self::BEFORE != 0
    }

    pub fn after(self) -> bool {
        self.0 & Self::AFTER != 0
    }

    pub fn inner(self) -> bool {
        self.0 & Self::INNER != 0
    }

    /// Active components in grammar order. An empty iterator represents none.
    pub fn keywords(self) -> impl Iterator<Item = &'static str> {
        [
            self.before().then_some("discard-before"),
            self.after().then_some("discard-after"),
            self.inner().then_some("discard-inner"),
        ]
        .into_iter()
        .flatten()
    }
}

// A separate byte for trim rounds every 64-bit style up by eight
// bytes. Three trim bits and three mode bits leave two for float.
// Resolve the non-inherited side only after computing text properties.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Spacing(u8);

impl Spacing {
    pub(super) fn new(mode: WhiteSpace, trim: WhiteSpaceTrim) -> Self {
        Self((mode as u8) << 3 | trim.0)
    }
}

impl Computed {
    pub fn float(&self) -> Float {
        [Float::None, Float::Left, Float::Right][usize::from(self.geometry().spacing.0 >> 6)]
    }

    pub(super) fn set_float(&mut self, side: Float) {
        self.geometry_mut().spacing.0 = (self.geometry().spacing.0 & 63) | ((side as u8) << 6);
    }

    pub fn white_space(&self) -> WhiteSpace {
        use WhiteSpace::*;
        // Keep this table in WhiteSpace discriminant order.
        [
            Normal,
            Pre,
            NoWrap,
            PreLine,
            PreWrap,
            BreakSpaces,
            PreserveBreaksNoWrap,
        ][usize::from((self.geometry().spacing.0 >> 3) & 7)]
    }

    pub fn white_space_trim(&self) -> WhiteSpaceTrim {
        WhiteSpaceTrim(self.geometry().spacing.0 & 7)
    }
}

type Shorthand = (Choice<WhiteSpace>, Choice<WhiteSpaceTrim>);

pub(super) fn shorthand(tokens: &[Token<'_>]) -> Option<Shorthand> {
    use WhiteSpace::*;
    // CSS-wide unset inherits the mode but resets the non-inherited trim.
    if let Some(mode) = Choice::parse(tokens, true, |_| None) {
        return Some((mode, Choice::parse(tokens, false, |_| None)?));
    }
    if let [Name(name) | EscapedName(name)] = tokens {
        for (word, mode) in [
            ("normal", Normal),
            ("pre", Pre),
            ("pre-line", PreLine),
            ("pre-wrap", PreWrap),
        ] {
            if escaped::matches(name, word) {
                return Some((Value(mode), Choice::Initial));
            }
        }
    }

    let mut collapse = None;
    let mut wrap = None;
    let mut edges = None;
    let mut rest = tokens;
    while let [Name(name) | EscapedName(name), tail @ ..] = rest {
        let is = |word| escaped::matches(name, word);
        if collapse.is_none() && is("collapse") {
            collapse = Some(Normal);
        } else if collapse.is_none() && is("preserve") {
            collapse = Some(PreWrap);
        } else if collapse.is_none() && is("preserve-breaks") {
            collapse = Some(PreLine);
        } else if collapse.is_none() && is("break-spaces") {
            collapse = Some(BreakSpaces);
        } else if wrap.is_none() && (is("wrap") || is("nowrap")) {
            wrap = Some(is("wrap"));
        } else if edges.is_none() {
            // The trim longhand is one group. Splitting it around another
            // component would accept an invalid shorthand.
            edges = Some(group(&mut rest)?);
            continue;
        } else {
            return None;
        }
        rest = trim(tail);
    }
    if tokens.is_empty() || !rest.is_empty() {
        return None;
    }
    let mode = match (collapse.unwrap_or(Normal), wrap.unwrap_or(true)) {
        (mode, true) => mode,
        (PreWrap, false) => Pre,
        (PreLine, false) => PreserveBreaksNoWrap,
        (Normal, false) => NoWrap,
        _ => return None,
    };
    Some((Value(mode), Value(edges.unwrap_or_default())))
}

pub(super) fn longhand(mut tokens: &[Token<'_>]) -> Option<WhiteSpaceTrim> {
    let edges = group(&mut tokens)?;
    tokens.is_empty().then_some(edges)
}

fn group(tokens: &mut &[Token<'_>]) -> Option<WhiteSpaceTrim> {
    let mut edges = WhiteSpaceTrim::default();
    while let [Name(name) | EscapedName(name), tail @ ..] = *tokens {
        let is = |word| escaped::matches(name, word);
        let flag = if is("discard-before") {
            WhiteSpaceTrim::BEFORE
        } else if is("discard-after") {
            WhiteSpaceTrim::AFTER
        } else if is("discard-inner") {
            WhiteSpaceTrim::INNER
        } else if edges == WhiteSpaceTrim::default() && is("none") {
            *tokens = trim(tail);
            return Some(edges);
        } else {
            break;
        };
        if edges.0 & flag != 0 {
            return None;
        }
        edges.0 |= flag;
        *tokens = trim(tail);
    }
    (edges != WhiteSpaceTrim::default()).then_some(edges)
}
