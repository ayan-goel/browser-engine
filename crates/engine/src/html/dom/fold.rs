//! Closed sections. What they hold leaves the tree of one drawing, so it
//! takes no room, loads nothing and cannot be clicked.
use super::{Document, NodeId, NodeKind};

impl Document {
    /// Keep only the summary of each closed `details`. Return every summary
    /// with the place of its section among all of them.
    pub fn fold(&mut self) -> Vec<(NodeId, usize)> {
        self.folded = true;
        let mut summaries = Vec::new();
        let mut closed = Vec::new();
        let mut count = 0;
        let mut stack = vec![self.root()];
        while let Some(node) = stack.pop().and_then(|id| Some((id, self.get(id)?))) {
            let (id, node) = node;
            if let NodeKind::Element { name, attributes } = &node.kind
                && name == "details"
            {
                let is = |child: &NodeId| {
                    let kind = self.get(*child).map(|node| &node.kind);
                    matches!(kind, Some(NodeKind::Element { name, .. }) if name == "summary")
                };
                let first = node.children.iter().copied().find(is);
                summaries.extend(first.map(|summary| (summary, count)));
                if !attributes.contains_key("open") {
                    closed.push((id, first));
                }
                count += 1;
            }
            stack.extend(node.children.iter().rev());
        }
        for (id, first) in closed {
            self.nodes[id.index].children = first.into_iter().collect();
        }
        summaries
    }

    /// Whether closed sections stay closed. A reader that cannot open one
    /// shows them all, since hidden text would be lost to it.
    pub(crate) fn folds(&self) -> bool {
        self.folded
    }
}

#[cfg(test)]
#[test]
fn only_the_first_summary_of_a_closed_section_remains() {
    let html = "<details><summary>A</summary>x<details open><summary>B</summary>y</details>\
        <summary>C</summary></details><details open>z</details><details>w</details>";
    let mut doc = crate::html::parse([html.as_bytes()], None).unwrap();
    let places: Vec<_> = doc.fold().into_iter().map(|(_, at)| at).collect();
    // The inner section keeps its number although nothing shows it.
    assert_eq!(places, [0, 1]);
    let mut text = String::new();
    let mut stack = vec![doc.root()];
    while let Some(node) = stack.pop().and_then(|id| doc.get(id)) {
        if let NodeKind::Text(part) = &node.kind {
            text += part;
        }
        stack.extend(node.children.iter().rev());
    }
    assert_eq!(text, "Az");
}
