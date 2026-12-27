//! A container paints in order-modified sequence, while its text runs
//! remain in document order for selection, search and accessibility.
use super::*;

pub(super) fn sort(items: &mut [ItemBox<'_>], children: &[Entry<'_>], input: &Input<'_>) {
    // Item ranges still refer to the unmodified source. Grouping anonymous
    // text first prevents reordering from joining previously separate runs.
    let key = |item: &ItemBox<'_>| {
        let id = children[item.range.start].id;
        input.styles.get(&id).map_or(0, |style| style.flex().order)
    };
    if !items.is_sorted_by_key(key) {
        items.sort_by_cached_key(key);
    }
}

pub(super) fn reordered(items: &[ItemBox<'_>]) -> bool {
    !items.is_sorted_by_key(|item| item.range.start)
}

#[derive(Default)]
pub(in crate::styled) struct Reading {
    first_item: usize,
    first_run: usize,
    // Destination of each run relative to this container.
    destination: Vec<usize>,
}

impl Reading {
    pub fn capture<'a>(
        items: &[ItemBox<'_>],
        layers: impl Iterator<Item = &'a Layer>,
        scene: &Scene,
    ) -> Self {
        if !reordered(items) {
            return Self::default();
        }
        // Measure completed layers only, after any stretch pass. The
        // permutation is bounded by the runs already in these children.
        let mut count = 0;
        let mut ranges: Vec<_> = items
            .iter()
            .zip(layers)
            .map(|(item, layer)| {
                let start = count;
                count += layer.scene.runs.len();
                (item.range.start, start..count)
            })
            .collect();
        ranges.sort_unstable_by_key(|(source, _)| *source);
        let mut destination = vec![0; count];
        for (new, old) in ranges.into_iter().flat_map(|(_, range)| range).enumerate() {
            destination[old] = new;
        }
        Self {
            first_item: scene.items.len(),
            first_run: scene.runs.len(),
            destination,
        }
    }

    pub fn restore(mut self, scene: &mut Scene) {
        if self.destination.is_empty() {
            return;
        }
        // Rebind both text paint kinds before moving the runs. Nested
        // containers already fixed their own reading order inside each
        // range. Neither hit order nor ownership of a link changes here.
        for item in &mut scene.items[self.first_item..] {
            if let Paint::Text { run, .. } | Paint::StretchedText { run, .. } = &mut item.paint {
                *run = self.first_run + self.destination[*run - self.first_run];
            }
        }
        let runs = &mut scene.runs[self.first_run..];
        debug_assert_eq!(runs.len(), self.destination.len());
        // Each swap places one run permanently. No glyph string is cloned.
        for i in 0..runs.len() {
            while self.destination[i] != i {
                let j = self.destination[i];
                runs.swap(i, j);
                self.destination.swap(i, j);
            }
        }
    }
}
