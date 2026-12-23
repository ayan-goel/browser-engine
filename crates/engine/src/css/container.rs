use super::{Computed, Display, Length, declaration::Choice};

#[derive(Clone, Copy, Default)]
pub(super) struct Context {
    inline_size: bool,
    pub in_run_in: bool,
    pub grid_item: bool,
    pub flex_item: bool,
    block_width: Option<f64>,
    pub query_width: Option<f64>,
}

impl Context {
    pub fn descend(self, container: Choice<bool>, style: &Computed) -> Self {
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
            | Display::RunInListItem => self.block_width,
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
            | Display::RunInFlowRootListItem => match style.width() {
                Length::Px(px) => Some(px),
                // A prefix can move into a narrower paragraph after the
                // cascade. Its DOM parent's width cannot resolve that basis.
                Length::Percent(_)
                    if style.positioned()
                        || style.display.is_run_in()
                        || self.in_run_in
                        || self.grid_item =>
                {
                    None
                }
                Length::Percent(percent) => self
                    .block_width
                    .map(|width| width * (percent / 100.))
                    .filter(|width| width.is_finite()),
                Length::Auto | Length::Calc { .. } => None,
            },
        };
        // An unresolved nearer container must not expose an outer width.
        let query_width = if !inline_size {
            self.query_width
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
            block_width,
            query_width,
        }
    }
}
