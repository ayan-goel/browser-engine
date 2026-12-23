use super::token::{
    Token::{self, EscapedName, Name, Space},
    escaped,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Block,
    Inline,
    None,
    Contents,
    ListItem,
}

impl Display {
    pub(super) fn parse(values: &[Token<'_>]) -> Option<Display> {
        match values {
            [Name(s)] if s.eq_ignore_ascii_case("none") => return Some(Self::None),
            [Name(s) | EscapedName(s)] if escaped::matches(s, "contents") => {
                return Some(Self::Contents);
            }
            _ => {}
        }
        // Only one identifier per role is valid. Dropping a duplicate or an
        // unknown mode here would let a partial value win the cascade.
        let mut outside = None;
        let mut flow = false;
        let mut list = false;
        for token in values {
            match token {
                Space => continue,
                Name(s) | EscapedName(s) if !flow && escaped::matches(s, "flow") => flow = true,
                Name(s) | EscapedName(s) if !list && escaped::matches(s, "list-item") => {
                    list = true
                }
                Name(s) | EscapedName(s) if outside.is_none() && escaped::matches(s, "block") => {
                    outside = Some(Self::Block)
                }
                Name(s) | EscapedName(s) if outside.is_none() && escaped::matches(s, "inline") => {
                    outside = Some(Self::Inline)
                }
                _ => return None,
            }
        }
        if list {
            return (outside != Some(Self::Inline)).then_some(Self::ListItem);
        }
        outside.or(flow.then_some(Self::Block))
    }

    pub(crate) fn is_block(self) -> bool {
        matches!(self, Self::Block | Self::ListItem)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListStyleType {
    Disc,
    Decimal,
    None,
}

impl ListStyleType {
    pub(super) fn parse(values: &[Token<'_>]) -> Option<Self> {
        let [Name(s) | EscapedName(s)] = values else {
            return None;
        };
        if escaped::matches(s, "disc") {
            Some(Self::Disc)
        } else if escaped::matches(s, "decimal") {
            Some(Self::Decimal)
        } else if escaped::matches(s, "none") {
            Some(Self::None)
        } else {
            None
        }
    }
}
