//! The adoption agency algorithm. It closes a formatting element whose end
//! tag arrives while a block opened inside it is still open: the part before
//! the block keeps the element, and the block gets a copy inside.
use super::*;

// Both counts come from the Standard. They bound the work for one end tag.
const OUTER: usize = 8;
const INNER: usize = 3;

impl Builder {
    pub(super) fn adopt(&mut self, tag: Tag, name: &str) -> Result<(), ParseError> {
        if let Some(&last) = self.open.last()
            && last.tag == tag
            && self.active_slot(|id, _| id == last.id).is_none()
        {
            self.pop();
            return Ok(());
        }
        for _ in 0..OUTER {
            let Some(slot) = self.active_slot(|_, known| known == tag) else {
                self.close_other(tag, name);
                return Ok(());
            };
            let Some((id, _)) = self.active[slot] else {
                return Ok(());
            };
            let Some(at) = self.position(id) else {
                self.active.remove(slot);
                return Ok(());
            };
            if !self.reaches(at) {
                return Ok(());
            }
            let block = (at + 1..self.open.len()).find(|&i| self.open[i].tag.special());
            let Some(block) = block else {
                self.open.truncate(at);
                self.active.remove(slot);
                return Ok(());
            };
            self.split(id, slot, at, block)?;
        }
        Ok(())
    }

    /// Move the block at `block` out of the formatting element at `at`.
    fn split(
        &mut self,
        id: NodeId,
        slot: usize,
        at: usize,
        mut block: usize,
    ) -> Result<(), ParseError> {
        let moved = self.open[block];
        let mut bookmark = slot;
        let mut last = moved.id;
        let mut node = block;
        for count in 1.. {
            node -= 1;
            if node == at {
                break;
            }
            let entry = self.open[node];
            let mut slot = self.active_slot(|id, _| id == entry.id);
            if count > INNER
                && let Some(known) = slot.take()
            {
                self.active.remove(known);
                bookmark -= usize::from(known < bookmark);
            }
            let Some(slot) = slot else {
                self.open.remove(node);
                block -= 1;
                continue;
            };
            let copy = self.loose_copy(entry.id)?;
            self.active[slot] = Some((copy, entry.tag));
            self.open[node].id = copy;
            if last == moved.id {
                bookmark = slot + 1;
            }
            self.shift(copy, last);
            last = copy;
        }

        let place = self.place(at - 1);
        self.steps += self.document.detach(last);
        self.steps += self.document.insert_node(place.parent, place.before, last);
        let inner = self.loose_copy(id)?;
        self.steps += self.document.move_children(moved.id, inner);
        self.document.insert_node(moved.id, None, inner);

        if let Some(slot) = self.active_slot(|known, _| known == id) {
            self.active.remove(slot);
            bookmark -= usize::from(slot < bookmark);
        }
        let entry = Open {
            id: inner,
            ..self.open[at]
        };
        self.active.insert(bookmark, Some((inner, entry.tag)));
        self.open.remove(at);
        self.open.insert(block, entry);
        self.measure(at, block, place.depth, moved.depth)
    }

    fn shift(&mut self, parent: NodeId, child: NodeId) {
        self.steps += self.document.detach(child);
        self.document.insert_node(parent, None, child);
    }

    /// A copy without a parent yet. Its depth is settled by `measure`.
    fn loose_copy(&mut self, id: NodeId) -> Result<NodeId, ParseError> {
        let token = self.copy(id)?;
        self.document
            .allocate(NodeKind::Element {
                name: token.name,
                attributes: token.attributes,
            })
            .ok_or(ParseError::Limit("nodes"))
    }

    /// Record depths after a split. The entries from `at` through `block`
    /// now form one chain, and everything below moved with the block.
    fn measure(
        &mut self,
        at: usize,
        block: usize,
        depth: usize,
        before: usize,
    ) -> Result<(), ParseError> {
        for (n, entry) in self.open[at..=block].iter_mut().enumerate() {
            entry.depth = depth + n;
        }
        // The new copy sits at `block`, one level inside the moved element.
        let after = self.open[block].depth;
        // INVARIANT: closed descendants move too and are not measured again.
        // They only stay within the depth limit if they never move deeper.
        if after > before {
            return Err(ParseError::Limit("nesting"));
        }
        for entry in &mut self.open[block + 1..] {
            entry.depth = entry.depth + after - before;
        }
        self.steps += self.open.len() - at;
        Ok(())
    }
}
