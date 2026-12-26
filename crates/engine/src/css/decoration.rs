//! Lines drawn along text. A box's own lines join those of its ancestors,
//! and each keeps the color of the box that drew it.
use super::{
    Computed, Float,
    color::Color,
    declaration::{Choice, Specified},
    text_spacing,
    token::Token::{self, EscapedName, Name, Space},
    units::Measure,
};
use crate::layout::{Lines, Stroke};

#[derive(Clone, Default)]
pub(super) struct Draft {
    over: bool,
    through: bool,
    // None is currentcolor, which the text itself supplies.
    color: Option<Color>,
    thickness: Option<Measure>,
}

/// Which of the three lines a box draws.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Kinds {
    under: bool,
    over: bool,
    through: bool,
}

#[derive(Clone)]
pub(super) enum Property {
    Line(Kinds),
    Color(Option<Color>),
    Thickness(Option<Measure>),
    Style,
    All(Kinds, Option<Color>, Option<Measure>),
}

fn is(token: &Token<'_>, name: &str) -> bool {
    matches!(token, Name(word) | EscapedName(word) if super::token::escaped::matches(word, name))
}

/// None of the four properties inherits. The lines of an ancestor reach a
/// descendant by propagation, so `inherit` adds nothing of its own.
fn resets(tokens: &[Token<'_>]) -> bool {
    matches!(tokens, [token] if ["initial", "unset", "inherit"].iter().any(|name| is(token, name)))
}

impl Kinds {
    /// Consume one keyword. False means it is not a line or is repeated.
    fn take(&mut self, token: &Token<'_>) -> bool {
        let line = if is(token, "underline") {
            &mut self.under
        } else if is(token, "overline") {
            &mut self.over
        } else if is(token, "line-through") {
            &mut self.through
        } else {
            return false;
        };
        !std::mem::replace(line, true)
    }
}

fn color(token: &Token<'_>) -> Option<Option<Color>> {
    Some(match Color::parse(&[*token])? {
        Color::Current => None,
        color => Some(color),
    })
}

fn thickness(token: &Token<'_>) -> Option<Option<Measure>> {
    if is(token, "auto") {
        return Some(None);
    }
    Measure::nonnegative(&[*token]).map(Some)
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        let reset = resets(tokens);
        Some(match (name, tokens) {
            ("text-decoration", _) if reset => Self::All(Kinds::default(), None, None),
            ("text-decoration", _) => Self::shorthand(tokens)?,
            ("text-decoration-line", _) if reset => Self::Line(Kinds::default()),
            ("text-decoration-line", [token]) if is(token, "none") => Self::Line(Kinds::default()),
            ("text-decoration-line", _) => {
                let mut kinds = Kinds::default();
                let mut words = tokens.iter().filter(|t| **t != Space);
                (words.all(|t| kinds.take(t)) && kinds != Kinds::default())
                    .then_some(Self::Line(kinds))?
            }
            ("text-decoration-color", _) if reset => Self::Color(None),
            ("text-decoration-color", [token]) => Self::Color(color(token)?),
            ("text-decoration-thickness", _) if reset => Self::Thickness(None),
            ("text-decoration-thickness", [token]) => Self::Thickness(thickness(token)?),
            // Double, dotted, dashed and wavy need another painter.
            ("text-decoration-style", [token]) if reset || is(token, "solid") => Self::Style,
            _ => return None,
        })
    }

    fn shorthand(tokens: &[Token<'_>]) -> Option<Self> {
        let mut kinds = Kinds::default();
        let (mut none, mut solid) = (false, false);
        let mut ink = None;
        let mut size = None;
        for token in tokens.iter().filter(|t| **t != Space) {
            // Each component may appear once, in any order.
            if kinds.take(token) {
                if none {
                    return None;
                }
            } else if is(token, "none") && !none && kinds == Kinds::default() {
                none = true;
            } else if is(token, "solid") && !solid {
                solid = true;
            } else if size.is_none()
                && let Some(value) = thickness(token)
            {
                size = Some(value);
            } else if ink.is_none()
                && let Some(value) = color(token)
            {
                ink = Some(value);
            } else {
                return None;
            }
        }
        Some(Self::All(kinds, ink.flatten(), size.flatten()))
    }

    pub fn apply(&self, style: &mut Specified) {
        match self {
            Self::Line(kinds) => set_lines(style, *kinds),
            Self::Color(value) => draft(style).color = value.clone(),
            Self::Thickness(value) => draft(style).thickness = *value,
            Self::Style => {}
            Self::All(kinds, color, thickness) => {
                set_lines(style, *kinds);
                // Most links only choose between a plain underline and
                // nothing. Neither needs the optional storage.
                if color.is_some() || thickness.is_some() || declared(style).is_some() {
                    let draft = draft(style);
                    draft.color = color.clone();
                    draft.thickness = *thickness;
                }
            }
        }
    }
}

fn declared(style: &Specified) -> Option<&Draft> {
    let extra = style.visual.as_ref()?.extra.as_ref()?;
    Some(&extra.decoration)
}

fn draft(style: &mut Specified) -> &mut Draft {
    let visual = style.visual.get_or_insert_with(Default::default);
    &mut visual.extra.get_or_insert_with(Default::default).decoration
}

fn set_lines(style: &mut Specified, kinds: Kinds) {
    style.text.underline = Choice::Value(kinds.under);
    if kinds.over || kinds.through || declared(style).is_some() {
        let draft = draft(style);
        draft.over = kinds.over;
        draft.through = kinds.through;
    }
}

/// UA value of `s`, `strike` and `del`.
pub(super) fn strike(style: &mut Specified) {
    draft(style).through = true;
}

/// Resolve the lines on this element's text. Returns the underline flag,
/// which ordinary links use alone, and the values that need more storage.
pub(super) fn resolve(
    (underline, own): (Choice<bool>, Option<&Draft>),
    parent: &Computed,
    output: &Computed,
    rem: f64,
    control: bool,
) -> (bool, Lines) {
    let under = matches!(underline, Choice::Value(true));
    let inherited = text_spacing::lines(parent);
    if own.is_none() && inherited == Lines::default() && !parent.underline {
        return (under, Lines::default());
    }
    // CSS Text Decoration keeps an ancestor's lines out of these boxes. The
    // table quirk clears the choice instead of declaring one.
    let stops = control
        || output.display.is_atomic()
        || output.float() != Float::None
        || output.position.out_of_flow()
        || matches!(underline, Choice::Initial);
    // An absent color follows the text. Freeze it once a descendant's text
    // differs, or a red word would break a blue line.
    let from = |stroke: Stroke| Stroke {
        color: stroke
            .color
            .or((output.color != parent.color).then_some(parent.color)),
        ..stroke
    };
    let em = output.font.size;
    let mine = own.map_or_else(Stroke::default, |own| Stroke {
        color: own.color.clone().map(|c| c.resolve(output.color, em, rem)),
        thickness: own.thickness.map(|m| m.pixels(em, rem) as f32),
    });
    let pick = |own: bool, inherited: Option<Stroke>| {
        own.then_some(mine)
            .or(inherited.filter(|_| !stops).map(from))
    };
    let under = pick(under, parent.underline.then_some(inherited.under));
    let lines = Lines {
        under: under.unwrap_or_default(),
        over: pick(own.is_some_and(|d| d.over), inherited.over),
        through: pick(own.is_some_and(|d| d.through), inherited.through),
    };
    (under.is_some(), lines)
}
