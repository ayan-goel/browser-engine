//! Inherited tracking, case and first-line indentation.
use super::{
    Computed, Length,
    declaration::{Choice, Specified},
    line_keywords::inherited,
    token::Token,
    units::Measure,
};
use crate::{
    font::Spacing,
    layout::{Case, Effect},
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextStyle {
    pub effect: Effect,
    pub indent: Length,
}

const INITIAL: TextStyle = TextStyle {
    effect: Effect {
        spacing: Spacing {
            letter: 0.,
            word: 0.,
        },
        case: Case::None,
        inside: false,
        generated: false,
    },
    indent: Length::Px(0.),
};

/// UA rules that stop inheritance. A control resets all four properties and
/// an HTML table only the indentation, which would repeat in every cell.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Reset {
    Nothing,
    Indent,
    All,
}

impl Reset {
    pub fn of(name: &str, control: bool) -> Self {
        match name {
            _ if control => Self::All,
            "table" => Self::Indent,
            _ => Self::Nothing,
        }
    }
}

// None selects the element's UA value, which is the parent's value unless
// `Reset` says otherwise.
type Declared<T> = Option<Choice<T>>;

#[derive(Clone, Copy, Default)]
pub(super) struct Draft {
    letter: Declared<Measure>,
    word: Declared<Measure>,
    case: Declared<Case>,
    indent: Declared<Measure>,
}

#[derive(Clone, Copy)]
pub(super) enum Property {
    Letter(Declared<Measure>),
    Word(Declared<Measure>),
    Case(Declared<Case>),
    Indent(Declared<Measure>),
}

fn declared<T, const N: usize>(tokens: &[Token<'_>], names: [(&str, T); N]) -> Option<Declared<T>> {
    use super::token::escaped;
    if let [Token::Name(word) | Token::EscapedName(word)] = tokens
        && ["revert", "revert-layer"]
            .iter()
            .any(|name| escaped::matches(word, name))
    {
        return Some(None);
    }
    inherited(tokens, names).map(Some)
}

fn length(
    tokens: &[Token<'_>],
    names: &[(&str, Measure)],
    percent: bool,
) -> Option<Declared<Measure>> {
    if let [token @ Token::Number(..)] = tokens {
        let value = Measure::parse(*token)?;
        return (percent || !matches!(value, Measure::Percent(_)))
            .then_some(Some(Choice::Value(value)));
    }
    match names {
        [name] => declared(tokens, [*name]),
        _ => declared(tokens, []),
    }
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        let normal = [("normal", Measure::Px(0.))];
        Some(match name {
            "letter-spacing" => Self::Letter(length(tokens, &normal, false)?),
            "word-spacing" => Self::Word(length(tokens, &normal, false)?),
            "text-indent" => Self::Indent(length(tokens, &[], true)?),
            "text-transform" => Self::Case(declared(
                tokens,
                [
                    ("none", Case::None),
                    ("uppercase", Case::Upper),
                    ("lowercase", Case::Lower),
                    ("capitalize", Case::Capitalize),
                ],
            )?),
            _ => return None,
        })
    }

    pub fn apply(self, style: &mut Specified) {
        let text = &mut style.visual.get_or_insert_with(Default::default).text;
        match self {
            Self::Letter(value) => text.letter = value,
            Self::Word(value) => text.word = value,
            Self::Case(value) => text.case = value,
            Self::Indent(value) => text.indent = value,
        }
    }
}

/// Resolve after the element's font size. Descendants share one allocation
/// until a declaration or a form control changes the value.
pub(super) fn resolve(
    draft: Option<Draft>,
    reset: Reset,
    parent: &Computed,
    em: f64,
    rem: f64,
) -> Option<Arc<TextStyle>> {
    let shared = parent.effects().and_then(|e| e.text.as_ref());
    if shared.is_none() && draft.is_none() {
        return None;
    }
    let draft = draft.unwrap_or_default();
    let ua = matches!(
        draft,
        Draft {
            letter: None,
            word: None,
            case: None,
            indent: None
        }
    );
    let from = shared.map_or(INITIAL, |text| **text);
    let keeps = match reset {
        Reset::Nothing => true,
        Reset::Indent => from.indent == INITIAL.indent,
        Reset::All => false,
    };
    if ua && keeps {
        return shared.cloned();
    }
    let control = reset == Reset::All;
    fn pick<T, U>(
        value: Declared<T>,
        control: bool,
        initial: U,
        parent: U,
        f: impl FnOnce(T) -> U,
    ) -> U {
        let ua = if control {
            Choice::Initial
        } else {
            Choice::Inherit
        };
        value.unwrap_or(ua).resolve(initial, parent, f)
    }
    let spacing = from.effect.spacing;
    let text = TextStyle {
        effect: Effect {
            spacing: Spacing {
                letter: pick(draft.letter, control, 0., spacing.letter, |m| {
                    m.pixels(em, rem)
                }),
                word: pick(draft.word, control, 0., spacing.word, |m| m.pixels(em, rem)),
            },
            case: pick(draft.case, control, Case::None, from.effect.case, |c| c),
            ..INITIAL.effect
        },
        // A percentage stays relative through inheritance. Each block uses
        // its own containing width at layout.
        indent: pick(
            draft.indent,
            reset != Reset::Nothing,
            INITIAL.indent,
            from.indent,
            |m| match m {
                Measure::Percent(n) => Length::Percent(n),
                _ => Length::Px(m.pixels(em, rem)),
            },
        ),
    };
    (text != INITIAL).then(|| Arc::new(text))
}

/// Mark text that the document does not contain. No element inherits from a
/// generated box, so the mark cannot spread.
pub(super) fn generated(text: Option<Arc<TextStyle>>) -> Arc<TextStyle> {
    let mut style = text.map_or(INITIAL, |text| *text);
    style.effect.generated = true;
    Arc::new(style)
}

impl Computed {
    fn text_style(&self) -> Option<&TextStyle> {
        self.effects()?.text.as_deref()
    }

    /// Used pixels. The keyword normal computes to zero.
    pub fn letter_spacing(&self) -> f64 {
        self.text_style().map_or(0., |t| t.effect.spacing.letter)
    }

    pub fn word_spacing(&self) -> f64 {
        self.text_style().map_or(0., |t| t.effect.spacing.word)
    }

    pub fn text_transform(&self) -> Case {
        self.text_style().map_or(Case::None, |t| t.effect.case)
    }

    pub fn text_indent(&self) -> Length {
        self.text_style().map_or(INITIAL.indent, |t| t.indent)
    }

    /// None keeps ordinary runs on the direct measurement and paint path.
    pub(crate) fn text_effect(&self) -> Option<&Effect> {
        self.text_style()
            .map(|t| &t.effect)
            .filter(|effect| **effect != INITIAL.effect)
    }
}
