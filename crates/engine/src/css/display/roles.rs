use super::Display;

impl Display {
    pub(crate) fn is_flex(self) -> bool {
        matches!(self, Self::Flex | Self::InlineFlex | Self::RunInFlex)
    }

    pub(crate) fn is_ruby(self) -> bool {
        matches!(self, Self::Ruby | Self::BlockRuby | Self::RunInRuby)
    }

    pub(crate) fn is_run_in(self) -> bool {
        matches!(
            self,
            Self::RunIn
                | Self::RunInFlex
                | Self::RunInListItem
                | Self::RunInRuby
                | Self::RunInFlowRoot
                | Self::RunInFlowRootListItem
        )
    }

    pub(crate) fn is_inline(self) -> bool {
        matches!(
            self,
            Self::Inline | Self::InlineListItem | Self::Ruby | Self::RubyBase | Self::RubyText
        ) || self.is_run_in()
            || self.is_atomic()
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
        matches!(
            self,
            Self::Flex | Self::Block | Self::ListItem | Self::BlockRuby
        ) || matches!(self, Self::FlowRoot | Self::FlowRootListItem)
            || self.is_table()
    }

    pub(crate) fn is_atomic(self) -> bool {
        matches!(
            self,
            Self::InlineBlock
                | Self::InlineFlex
                | Self::RunInFlex
                | Self::InlineFlowRootListItem
                | Self::RunInFlowRoot
                | Self::RunInFlowRootListItem
        )
    }

    pub(crate) fn independent(self) -> bool {
        self.is_atomic() || matches!(self, Self::Flex | Self::FlowRoot | Self::FlowRootListItem)
    }

    pub(crate) fn is_list_item(self) -> bool {
        matches!(
            self,
            Self::ListItem
                | Self::InlineListItem
                | Self::FlowRootListItem
                | Self::RunInListItem
                | Self::InlineFlowRootListItem
                | Self::RunInFlowRootListItem
        )
    }

    pub(in crate::css) fn adjusted(
        self,
        name: &str,
        root: bool,
        context: super::super::container::Context,
    ) -> Self {
        let in_run_in = context.in_run_in;
        // A contents wrapper passes item adjustment to its children,
        // but only a root contents box itself becomes a block.
        let blockify = root || context.flex_item;
        if context.flex_item && self == Self::Inline {
            return Self::Block;
        }
        if self.is_flex() {
            return if blockify {
                Self::Flex
            } else if in_run_in {
                Self::InlineFlex
            } else {
                self
            };
        }
        if blockify && self.is_table() && self != Self::Table {
            return Self::Block;
        }
        if blockify {
            match self {
                Self::Ruby | Self::RunInRuby => return Self::BlockRuby,
                Self::RubyBase | Self::RubyText => return Self::Block,
                _ => {}
            }
        }
        // CSS Display §2.7 drops flow-root when blockifying an inline
        // block or run-in flow root. The marker flag survives either change.
        if blockify && (self.is_run_in() || self.is_atomic()) {
            return if self.is_list_item() {
                Self::ListItem
            } else {
                Self::Block
            };
        }
        if in_run_in && self == Self::BlockRuby {
            return Self::Ruby;
        }
        if in_run_in && !self.is_table() && (self.is_block() || self.is_atomic()) {
            return if self.is_list_item() {
                Self::InlineFlowRootListItem
            } else {
                Self::InlineBlock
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
        if blockify && self == Self::InlineListItem {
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
