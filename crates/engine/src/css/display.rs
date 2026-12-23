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
    Grid,
    InlineGrid,
    RunInGrid,
    Table,
    InlineTable,
    TableColumn,
    TableColumnGroup,
    TableCaption,
    RunInTable,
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
    InlineBlock,
    InlineFlowRootListItem,
    RunInFlowRoot,
    RunInFlowRootListItem,
    Flex,
    InlineFlex,
    RunInFlex,
}

enum Inner {
    Grid,
    Flex,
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
            [Name(s) | EscapedName(s)] if escaped::matches(s, "inline-table") => {
                return Some(Self::InlineTable);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "table-column") => {
                return Some(Self::TableColumn);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "table-column-group") => {
                return Some(Self::TableColumnGroup);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "table-caption") => {
                return Some(Self::TableCaption);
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
            [Name(s) | EscapedName(s)] if escaped::matches(s, "inline-block") => {
                return Some(Self::InlineBlock);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "inline-grid") => {
                return Some(Self::InlineGrid);
            }
            [Name(s) | EscapedName(s)] if escaped::matches(s, "inline-flex") => {
                return Some(Self::InlineFlex);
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
                Name(s) | EscapedName(s) if inner.is_none() && escaped::matches(s, "grid") => {
                    inner = Some(Inner::Grid)
                }
                Name(s) | EscapedName(s) if inner.is_none() && escaped::matches(s, "flex") => {
                    inner = Some(Inner::Flex)
                }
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
            (None | Some(Self::Block), Some(Inner::Grid), false) => Some(Self::Grid),
            (Some(Self::Inline), Some(Inner::Grid), false) => Some(Self::InlineGrid),
            (Some(Self::RunIn), Some(Inner::Grid), false) => Some(Self::RunInGrid),
            (_, Some(Inner::Grid), _) => None,
            (None | Some(Self::Block), Some(Inner::Flex), false) => Some(Self::Flex),
            (Some(Self::Inline), Some(Inner::Flex), false) => Some(Self::InlineFlex),
            (Some(Self::RunIn), Some(Inner::Flex), false) => Some(Self::RunInFlex),
            (_, Some(Inner::Flex), _) => None,
            (None | Some(Self::Block), Some(Inner::Table), false) => Some(Self::Table),
            (Some(Self::Inline), Some(Inner::Table), false) => Some(Self::InlineTable),
            (Some(Self::RunIn), Some(Inner::Table), false) => Some(Self::RunInTable),
            (_, Some(Inner::Table), _) => None,
            // Ruby alone defaults to inline. Internal roles never take an outer keyword.
            (None | Some(Self::Inline), Some(Inner::Ruby), false) => Some(Self::Ruby),
            (Some(Self::Block), Some(Inner::Ruby), false) => Some(Self::BlockRuby),
            (Some(Self::RunIn), Some(Inner::Ruby), false) => Some(Self::RunInRuby),
            (_, Some(Inner::Ruby), _) => None,
            (Some(Self::Inline), None | Some(Inner::Flow), false) => Some(Self::Inline),
            (Some(Self::Inline), None | Some(Inner::Flow), true) => Some(Self::InlineListItem),
            (Some(Self::Inline), Some(Inner::FlowRoot), false) => Some(Self::InlineBlock),
            (Some(Self::Inline), Some(Inner::FlowRoot), true) => Some(Self::InlineFlowRootListItem),
            (Some(Self::RunIn), Some(Inner::FlowRoot), false) => Some(Self::RunInFlowRoot),
            (Some(Self::RunIn), Some(Inner::FlowRoot), true) => Some(Self::RunInFlowRootListItem),
            (Some(Self::RunIn), _, true) => Some(Self::RunInListItem),
            (Some(Self::RunIn), _, false) => Some(Self::RunIn),
            (_, Some(Inner::FlowRoot), true) => Some(Self::FlowRootListItem),
            (_, Some(Inner::FlowRoot), false) => Some(Self::FlowRoot),
            (_, _, true) => Some(Self::ListItem),
            (_, _, false) => Some(Self::Block),
        }
    }
}

mod roles;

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
