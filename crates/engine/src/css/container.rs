use super::{Computed, Display, declaration::Choice};

#[derive(Clone, Copy, Default)]
pub(super) struct Context {
    inline_size: bool,
    pub in_run_in: bool,
    pub grid_item: bool,
    pub flex_item: bool,
    // Group presence flags with the other booleans. Two Option<f64>
    // fields would each pad a discriminant to eight bytes per ancestor.
    has_block_width: bool,
    has_query_width: bool,
    block_width: f64,
    query_width: f64,
}

impl Context {
    pub fn query_width(self) -> Option<f64> {
        self.has_query_width.then_some(self.query_width)
    }

    pub fn descend(self, container: Choice<bool>, style: &Computed) -> Self {
        let parent_width = self.has_block_width.then_some(self.block_width);
        let inline_size = container.resolve(false, self.inline_size, |v| v);
        // The style map survives resize. Only propagate content widths
        // independent of the viewport, following normal flow's percentage basis.
        let block_width = match style.display {
            // Even a definite flex basis can shrink after cascade.
            _ if self.flex_item && style.display != Display::Contents => None,
            // Content can widen even a declared table or cell. Its used
            // width is unavailable until layout has measured every row.
            Display::None
            | Display::Table
            | Display::InlineTable
            | Display::TableColumn
            | Display::TableColumnGroup
            | Display::TableCaption
            | Display::RunInTable
            | Display::TableRow
            | Display::TableCell
            | Display::TableRowGroup
            | Display::TableHeaderGroup
            | Display::TableFooterGroup => None,
            Display::Inline
            | Display::Ruby
            | Display::RubyBase
            | Display::RubyText
            | Display::RunInRuby
            | Display::InlineListItem
            | Display::Contents
            | Display::RunIn
            | Display::RunInListItem => parent_width,
            Display::Grid
            | Display::InlineGrid
            | Display::RunInGrid
            | Display::Flex
            | Display::InlineFlex
            | Display::RunInFlex
            | Display::Block
            | Display::BlockRuby
            | Display::ListItem
            | Display::FlowRoot
            | Display::FlowRootListItem
            | Display::InlineBlock
            | Display::InlineFlowRootListItem
            | Display::RunInFlowRoot
            | Display::RunInFlowRootListItem => {
                // Moved boxes and grid items may have a different percentage
                // basis for their padding even when their width is fixed.
                let basis = if style.positioned()
                    || style.display.is_run_in()
                    || self.in_run_in
                    || self.grid_item
                {
                    None
                } else {
                    parent_width
                };
                style.content_width(basis).filter(|width| width.is_finite())
            }
        };
        // An unresolved nearer container must not expose an outer width.
        let query_width = if !inline_size {
            self.query_width()
        } else if style.display.is_block() || style.display.is_atomic() {
            block_width
        } else {
            None
        };
        Self {
            inline_size,
            // Boxless ancestors preserve item status. A grid track can be wider
            // than its container, so percentage items have no static basis.
            grid_item: style.display.is_grid()
                || self.grid_item && style.display == Display::Contents,
            flex_item: style.display.is_flex()
                || self.flex_item && style.display == Display::Contents,
            in_run_in: (style.display.is_run_in() || self.in_run_in)
                && !style.display.is_block()
                && !style.display.is_atomic(),
            has_block_width: block_width.is_some(),
            has_query_width: query_width.is_some(),
            block_width: block_width.unwrap_or_default(),
            query_width: query_width.unwrap_or_default(),
        }
    }
}
