use super::*;

pub(super) enum Visit<'a> {
    Enter(NodeId, &'a Computed, Option<usize>, usize),
    Prefix(NodeId, &'a Computed, Option<usize>),
    Boundary(Option<NodeId>),
    Finish,
    MeasureBox(NodeId),
    GridEnd,
    GridRow,
    Captions(Box<table::Captions<'a>>),
    Table(Box<table::Cursor<'a>>),
    ResumeSequence,
    CloseAtomic,
    RestoreCounter(Option<marker::Counter>),
    RestoreWrap(usize, bool),
    End(InlineBox<'a>),
    Close(BoxStart, Block, &'a Computed, Option<usize>),
}

impl<'a> Visit<'a> {
    pub fn children(
        stack: &mut Vec<Self>,
        ids: &[NodeId],
        style: &'a Computed,
        link: Option<usize>,
    ) {
        // The source-order counter pass and visual traversal need the
        // same sibling boundary for restoring implicit list scopes.
        let end = stack.len();
        stack.extend(
            ids.iter()
                .rev()
                .map(|&id| Self::Enter(id, style, link, end)),
        );
    }
}
