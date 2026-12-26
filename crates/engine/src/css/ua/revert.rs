//! Rollback of author rules to the values in `Base`.
use super::*;
use crate::css::{
    inline_shift,
    token::{Token, escaped},
};

/// `revert` and `revert-layer` for the properties above. The cascade has no
/// author layers, so both return to the UA value and drop any attribute.
#[derive(Clone, Copy)]
pub(in crate::css) enum Revert {
    Align,
    Vertical,
    Sizing,
    Spacing,
    Collapse,
    Layout,
}

impl Revert {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        let [Token::Name(word) | Token::EscapedName(word)] = tokens else {
            return None;
        };
        if !escaped::matches(word, "revert") && !escaped::matches(word, "revert-layer") {
            return None;
        }
        Some(match name {
            "text-align" => Self::Align,
            "vertical-align" => Self::Vertical,
            "box-sizing" => Self::Sizing,
            "border-spacing" => Self::Spacing,
            "border-collapse" => Self::Collapse,
            "table-layout" => Self::Layout,
            _ => return None,
        })
    }

    pub fn apply(self, style: &mut Specified) {
        match self {
            Self::Align => style.text.align = style.ua.align,
            Self::Vertical => {
                style.vertical = style.ua.vertical;
                inline_shift::set(style, None);
            }
            Self::Sizing => style.sizing = style.ua.sizing,
            // An absent choice falls back to `separation`.
            Self::Spacing => {
                if let Some(draft) = &mut style.visual {
                    draft.spacing = None;
                }
            }
            Self::Collapse => {
                if let Some(draft) = &mut style.visual {
                    draft.collapse = None;
                }
            }
            Self::Layout => {
                if let Some(draft) = &mut style.visual {
                    draft.fixed = None;
                }
            }
        }
    }
}
