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
    RunIn,
    RunInListItem,
    Table,
    TableRow,
    TableCell,
    TableRowGroup,
    TableHeaderGroup,
    TableFooterGroup,
    Ruby,
    BlockRuby,
    RunInRuby,
    RubyBase,
    RubyText,
}

enum Inner {
    Flow,
    Ruby,
    FlowRoot,
    Table,
}

impl Display {
    pub(super) fn parse(values: &[Token<'_>]) -> Option<Display> {
        match values {
            [Name(s)] if s.eq_ignore_ascii_case("none") => return Some(Self::None),
            [Name(s) | EscapedName(s)] if escaped::matches(s, "contents") => {
                return Some(Self::Contents);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "table-row") => {
                return Some(Self::TableRow);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "table-cell") => {
                return Some(Self::TableCell);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "table-row-group") => {
                return Some(Self::TableRowGroup);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "table-header-group") => {
                return Some(Self::TableHeaderGroup);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "table-footer-group") => {
                return Some(Self::TableFooterGroup);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "ruby-base") => {
                return Some(Self::RubyBase);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "ruby-text") => {
                return Some(Self::RubyText);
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
                Name(s) | EscapedName(s) if inner.is_none() && escaped::matches(s, "table") => {
                    inner = Some(Inner::Table)
                }
                Name(s) | EscapedName(s) if inner.is_none() && escaped::matches(s, "flow") => {
                    inner = Some(Inner::Flow)
                }
                Name(s) | EscapedName(s) if inner.is_none() && escaped::matches(s, "flow-root") => {
                    inner = Some(Inner::FlowRoot)
                }
                Name(s) | EscapedName(s) if inner.is_none() && escaped::matches(s, "ruby") => {
                    inner = Some(Inner::Ruby)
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
                Name(s) | EscapedName(s) if outside.is_none() && escaped::matches(s, "run-in") => {
                    outside = Some(Self::RunIn)
                }
                _ => return None,
            }
        }
        match (outside, inner, list) {
            (None, None, false) => None,
            (None | Some(Self::Block), Some(Inner::Table), false) => Some(Self::Table),
            (_, Some(Inner::Table), _) => None,
            // Ruby alone defaults to inline. Internal roles never take an outer keyword.
            (None | Some(Self::Inline), Some(Inner::Ruby), false) => Some(Self::Ruby),
            (Some(Self::Block), Some(Inner::Ruby), false) => Some(Self::BlockRuby),
            (Some(Self::RunIn), Some(Inner::Ruby), false) => Some(Self::RunInRuby),
            (_, Some(Inner::Ruby), _) => None,
            (Some(Self::Inline), None | Some(Inner::Flow), false) => Some(Self::Inline),
            (Some(Self::Inline), None | Some(Inner::Flow), true) => Some(Self::InlineListItem),
            (Some(Self::Inline), Some(Inner::FlowRoot), _) => None,
            (Some(Self::RunIn), Some(Inner::FlowRoot), _) => None,
            (Some(Self::RunIn), _, true) => Some(Self::RunInListItem),
            (Some(Self::RunIn), _, false) => Some(Self::RunIn),
            (_, Some(Inner::FlowRoot), true) => Some(Self::FlowRootListItem),
            (_, Some(Inner::FlowRoot), false) => Some(Self::FlowRoot),
            (_, _, true) => Some(Self::ListItem),
            (_, _, false) => Some(Self::Block),
        }
    }

    pub(crate) fn is_ruby(self) -> bool {
        matches!(self, Self::Ruby | Self::BlockRuby | Self::RunInRuby)
    }

    pub(crate) fn is_run_in(self) -> bool {
        matches!(self, Self::RunIn | Self::RunInListItem | Self::RunInRuby)
    }

    pub(crate) fn is_inline(self) -> bool {
        matches!(
            self,
            Self::Inline | Self::InlineListItem | Self::Ruby | Self::RubyBase | Self::RubyText
        ) || self.is_run_in()
    }

    pub(crate) fn is_table(self) -> bool {
        matches!(
            self,
            Self::Table
                | Self::TableRow
                | Self::TableCell
                | Self::TableRowGroup
                | Self::TableHeaderGroup
                | Self::TableFooterGroup
        )
    }

    pub(crate) fn is_block(self) -> bool {
        matches!(self, Self::Block | Self::ListItem | Self::BlockRuby)
            || self.is_flow_root()
            || self.is_table()
    }

    pub(crate) fn is_flow_root(self) -> bool {
        matches!(self, Self::FlowRoot | Self::FlowRootListItem)
    }

    pub(crate) fn is_list_item(self) -> bool {
        matches!(
            self,
            Self::ListItem | Self::InlineListItem | Self::FlowRootListItem | Self::RunInListItem
        )
    }

    pub(super) fn adjusted(self, name: &str, root: bool, in_run_in: bool) -> Self {
        // Internal roles require a table parent. At the document root
        // blockification replaces the internal role before inheritance.
        if root && self.is_table() && self != Self::Table {
            return Self::Block;
        }
        if root {
            match self {
                Self::Ruby | Self::RunInRuby => return Self::BlockRuby,
                Self::RubyBase | Self::RubyText => return Self::Block,
                _ => {}
            }
        }
        if root && self.is_run_in() {
            return if self.is_list_item() {
                Self::ListItem
            } else {
                Self::Block
            };
        }
        // Nested flow run-ins participate in their ancestor's inline group.
        if in_run_in && self == Self::RunInRuby {
            return Self::Ruby;
        }
        if in_run_in && self.is_run_in() {
            return if self.is_list_item() {
                Self::InlineListItem
            } else {
                Self::Inline
            };
        }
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
