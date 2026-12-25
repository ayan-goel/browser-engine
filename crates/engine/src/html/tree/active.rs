//! Formatting elements that stay in force until their own end tag, even when
//! a paragraph or cell around them closes first.
use super::*;

/// An empty entry is a marker. Cells, captions, objects and templates place
/// one so that formatting outside does not reach in, nor inside leak out.
pub(super) type Active = Option<(NodeId, Tag)>;

impl Builder {
    pub(super) fn mark(&mut self) {
        self.active.push(None);
    }

    pub(super) fn clear_to_marker(&mut self) {
        while let Some(Some(_)) = self.active.pop() {
            self.steps += 1;
        }
    }

    pub(super) fn active_slot(&mut self, hit: impl Fn(NodeId, Tag) -> bool) -> Option<usize> {
        for at in (0..self.active.len()).rev() {
            self.steps += 1;
            let (id, tag) = self.active[at]?;
            if hit(id, tag) {
                return Some(at);
            }
        }
        None
    }

    /// Insert a formatting element and remember it. A fourth identical one
    /// replaces the first, so unclosed copies do not pile up.
    pub(super) fn insert_formatting(&mut self, token: &mut Start) -> Step {
        self.reconstruct()?;
        let entry = self.insert(token)?;
        let mut same = 0;
        let mut earliest = 0;
        for at in (0..self.active.len()).rev() {
            let Some((id, tag)) = self.active[at] else {
                break;
            };
            self.steps += 1;
            if tag == entry.tag && self.attributes(id) == self.attributes(entry.id) {
                same += 1;
                earliest = at;
            }
        }
        if same >= 3 {
            self.active.remove(earliest);
        }
        self.active.push(Some((entry.id, entry.tag)));
        Ok(Done)
    }

    fn attributes(&self, id: NodeId) -> Option<&Attributes> {
        match &self.document.get(id)?.kind {
            NodeKind::Element { attributes, .. } => Some(attributes),
            _ => None,
        }
    }

    /// Open again every remembered element that something else closed. All
    /// of them end up nested, so the depth limit also bounds this list.
    pub(super) fn reconstruct(&mut self) -> Result<(), ParseError> {
        let mut first = self.active.len();
        while first > 0
            && let Some((id, _)) = self.active[first - 1]
            && self.position(id).is_none()
        {
            first -= 1;
        }
        for at in first..self.active.len() {
            let Some((id, _)) = self.active[at] else {
                break;
            };
            let mut token = self.copy(id)?;
            let entry = self.insert(&mut token)?;
            self.active[at] = Some((entry.id, entry.tag));
        }
        Ok(())
    }

    /// A second element for the tag that made `id`. No script runs while
    /// parsing, so the element still holds exactly its tag's attributes.
    pub(super) fn copy(&mut self, id: NodeId) -> Result<Start, ParseError> {
        let Some(NodeKind::Element { name, attributes }) =
            self.document.get(id).map(|node| &node.kind)
        else {
            return Err(ParseError::Limit("nodes"));
        };
        // Charge the map's own storage too. Short attributes cost more
        // memory than their text.
        let bytes: usize = attributes.iter().map(|(k, v)| 64 + k.len() + v.len()).sum();
        self.copied += bytes;
        if self.copied > MAX_COPIED {
            return Err(ParseError::Limit("copied attributes"));
        }
        Ok(Start::new(name.clone(), attributes.clone()))
    }
}
