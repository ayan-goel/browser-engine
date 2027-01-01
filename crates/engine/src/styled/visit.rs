use super::*;

pub(super) enum Visit<'a> {
    Enter(NodeId, &'a Computed, Option<usize>, usize),
    Positioned(NodeId, Option<usize>, Option<f64>),
    Prefix(NodeId, &'a Computed, Option<usize>),
    Boundary(Option<NodeId>),
    Finish,
    MeasureBox(NodeId),
    GridEnd,
    GridRow,
    Captions(Box<table::Captions<'a>>),
    Table(Box<table::Cursor<'a>>),
    ResumeSequence,
    CloseAtomic(Float),
    Flex(Box<flex::Cursor<'a>>),
    Tracks(Box<tracks::Cursor<'a>>),
    RestoreCounter(Option<marker::Counter>),
    RestoreWrap(usize, bool),
    End(InlineBox<'a>),
    Relative(Box<relative::Scope>),
    Transform(transform::Scope<'a>),
    Crop(crop::Scope<'a>),
    Group(group::Scope),
    Legend(Legend),
    Floats(Option<Box<floats::Exclusions>>),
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

// Tables and flex rows use box children. Flatten only boxless wrappers,
// preserving each text node’s inherited style and source link.
#[derive(Clone, Copy)]
pub(super) struct Entry<'a> {
    pub id: NodeId,
    pub inherited: &'a Computed,
    pub link: Option<usize>,
}

impl<'a> Entry<'a> {
    pub fn anchor(self, input: &Input<'a>) -> Option<&'a String> {
        let plan = input
            .plan
            .as_ref()
            .expect("box children bind source owners");
        match &input.doc.get(self.id).unwrap().kind {
            NodeKind::Element { attributes, .. } => attributes
                .get("id")
                .filter(|key| plan.anchors.get(key.as_str()) == Some(&self.id)),
            _ => None,
        }
    }

    pub fn children(self, input: &Input<'a>) -> Vec<Self> {
        let mut out = Vec::new();
        let mut stack = vec![self];
        while let Some(parent) = stack.pop() {
            if parent.id != self.id {
                match &input.doc.get(parent.id).unwrap().kind {
                    NodeKind::Element { .. } => {
                        match input.styles.get(&parent.id).map(|s| s.display) {
                            None | Some(Display::None) => continue,
                            Some(Display::Contents) => {}
                            _ => {
                                out.push(parent);
                                continue;
                            }
                        }
                    }
                    NodeKind::Text(_) => {
                        out.push(parent);
                        continue;
                    }
                    _ => continue,
                }
            }
            let inherited = input.styles.get(&parent.id).unwrap_or(parent.inherited);
            for &id in input.doc.get(parent.id).unwrap().children.iter().rev() {
                let link = input
                    .plan
                    .as_ref()
                    .unwrap()
                    .links
                    .get(&id)
                    .copied()
                    .or(parent.link);
                stack.push(Self {
                    id,
                    inherited,
                    link,
                });
            }
        }
        out
    }
}
