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
    InlineListItem,
    FlowRoot,
    FlowRootListItem,
}

enum Inner {
    Flow,
    FlowRoot,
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
        let mut inner = None;
        let mut list = false;
        for token in values {
            match token {
                Space => continue,
                Name(s) | EscapedName(s) if inner.is_none() && escaped::matches(s, "flow") => {
                    inner = Some(Inner::Flow)
                }
                Name(s) | EscapedName(s) if inner.is_none() && escaped::matches(s, "flow-root") => {
                    inner = Some(Inner::FlowRoot)
                }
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
        match (outside, inner, list) {
            (None, None, false) => None,
            (Some(Self::Inline), None | Some(Inner::Flow), false) => Some(Self::Inline),
            (Some(Self::Inline), None | Some(Inner::Flow), true) => Some(Self::InlineListItem),
            (Some(Self::Inline), Some(Inner::FlowRoot), _) => None,
            (_, Some(Inner::FlowRoot), true) => Some(Self::FlowRootListItem),
            (_, Some(Inner::FlowRoot), false) => Some(Self::FlowRoot),
            (_, _, true) => Some(Self::ListItem),
            (_, _, false) => Some(Self::Block),
        }
    }

    pub(crate) fn is_inline(self) -> bool {
        matches!(self, Self::Inline | Self::InlineListItem)
    }

    pub(crate) fn is_block(self) -> bool {
        matches!(self, Self::Block | Self::ListItem) || self.is_flow_root()
    }

    pub(crate) fn is_flow_root(self) -> bool {
        matches!(self, Self::FlowRoot | Self::FlowRootListItem)
    }

    pub(crate) fn is_list_item(self) -> bool {
        matches!(
            self,
            Self::ListItem | Self::InlineListItem | Self::FlowRootListItem
        )
    }

    pub(super) fn adjusted(self, name: &str, root: bool) -> Self {
        // Resolve inheritance first. Image discovery and layout must see
        // the same suppression even when the parent supplied contents.
        // Blockification changes only the outer role of a root list item.
        if root && self == Self::InlineListItem {
            return Self::ListItem;
        }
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
