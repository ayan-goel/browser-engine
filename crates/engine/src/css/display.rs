use super::token::{
    Token::{self, EscapedName, Name},
    escaped, trim,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Block,
    Inline,
    None,
    Contents,
}

impl Display {
    pub(super) fn parse(values: &[Token<'_>]) -> Option<Display> {
        let [Name(first) | EscapedName(first), rest @ ..] = values else {
            return None;
        };
        // CSS Display allows either order. Only flow can omit the outer type
        // here, and no unrecognized token may survive as a partial override.
        let outside = match trim(rest) {
            [] if first.eq_ignore_ascii_case("none") => return Some(Display::None),
            [] if escaped::matches(first, "contents") => return Some(Display::Contents),
            [] if escaped::matches(first, "flow") => return Some(Display::Block),
            [] => first,
            [Name(second) | EscapedName(second)] if escaped::matches(first, "flow") => second,
            [Name(second) | EscapedName(second)] if escaped::matches(second, "flow") => first,
            _ => return None,
        };
        if escaped::matches(outside, "block") {
            Some(Display::Block)
        } else if escaped::matches(outside, "inline") {
            Some(Display::Inline)
        } else {
            None
        }
    }

    pub(super) fn adjusted(self, name: &str, root: bool) -> Self {
        // Resolve inheritance first. Image discovery and layout must see
        // the same suppression even when the parent supplied contents.
        if self != Self::Contents {
            return self;
        }
        if root {
            return Self::Block;
        }
        // CSS Display 3 Appendix B. The fixture tree has no namespaces,
        // so suppress foreign roots without interpreting their descendants.
        match name {
            "br" | "wbr" | "meter" | "progress" | "canvas" | "embed" | "object" | "audio"
            | "iframe" | "img" | "video" | "frame" | "frameset" | "input" | "textarea"
            | "select" | "svg" | "math" => Self::None,
            _ => Self::Contents,
        }
    }
}
