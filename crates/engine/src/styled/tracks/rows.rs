//! Size rows from formatted items, then move each item into its area.
use super::demand::{Demand, Floor};
use super::*;
use std::collections::HashMap;

impl Cursor<'_> {
    // Distance that moves each baseline item down to the lowest baseline
    // among those that start in the same row.
    fn shims(&self, layers: &[flex::Layer]) -> Vec<f64> {
        let mut shims = vec![0.; self.items.len()];
        let mut lowest: HashMap<usize, f64> = HashMap::new();
        let aligned = || {
            let pairs = self.order.iter().zip(layers);
            pairs.filter(|(i, _)| self.items[**i].on_baseline())
        };
        let ascent =
            |index: usize, layer: &flex::Layer| layer.baseline(&self.items[index], layer.height);
        for (&index, layer) in aligned() {
            let row = self.areas[index][1].start;
            let lowest = lowest.entry(row).or_insert(f64::NEG_INFINITY);
            *lowest = lowest.max(ascent(index, layer));
        }
        for (&index, layer) in aligned() {
            shims[index] = lowest[&self.areas[index][1].start] - ascent(index, layer);
        }
        shims
    }

    fn heights(&self, layers: &[flex::Layer]) -> Vec<Demand> {
        let shims = self.shims(layers);
        let pairs = self.order.iter().zip(layers);
        let demands = pairs.map(|(&index, layer)| {
            let item = &self.items[index];
            let shim = shims[index];
            let edges = item.vertical() + shim;
            let floor = match item.edge {
                Some(_) if item.height.is_some() => Floor::Fixed(layer.height + edges),
                Some(edge) if !edge.style.auto_min_height() => Floor::Fixed(item.tall.min + edges),
                _ => Floor::Content(edges),
            };
            let height = (layer.height + edges).min(1e12);
            Demand {
                range: self.areas[index][1].clone(),
                floor,
                minimum: height,
                preferred: height,
            }
        });
        demands.collect()
    }

    /// Size every row. Items still waiting cannot change the result.
    pub(super) fn settle(&mut self, flow: &Flow<'_>) {
        let demands = self.heights(&self.aside.layers);
        let content = self.parent.inherited.flex().lines;
        let gap = self.room.gap;
        let mut used = axis::sizer(&mut self.tracks, gap, content).run(&demands, self.room.space());
        if flow.block.height.is_none() && axis::has_percent(&self.tracks) {
            // §7.2.1. Percentages first behave as auto to find the height,
            // then resolve against it. The height itself stays.
            for track in &mut self.tracks {
                track.resolve(Some(used));
            }
            let space = Space::Definite(used);
            used = axis::sizer(&mut self.tracks, gap, content).run(&demands, space);
        }
        self.rows = Some((Edges::new(&self.tracks, used, gap, content), used));
    }

    /// The next item that must spread over the height of its rows.
    pub(super) fn again(&mut self, passes: &mut flex::Passes) -> Option<flex::Again> {
        let Self {
            aside,
            items,
            areas,
            rows,
            order,
            ..
        } = self;
        let (edges, _) = rows.as_ref()?;
        aside.repeat(passes, |layers| {
            let turns = order.iter().zip(layers).enumerate();
            turns
                .filter_map(|(turn, (&index, layer))| {
                    let item = &items[index];
                    let area = edges.area(&areas[index][1]);
                    let height = item
                        .stretches()
                        .then(|| item.stretched(area.end - area.start))?;
                    item.again(index, (turn, layer), height)
                })
                .collect()
        })
    }

    pub(super) fn place(&mut self, flow: &mut Flow<'_>) {
        let (edges, used) = self.rows.take().expect("rows settle before placement");
        let layers = std::mem::take(&mut self.aside.layers);
        let shims = self.shims(&layers);
        let mut layers: Vec<_> = self.order.iter().zip(layers).collect();
        // Restore visual order regardless of which rows settled first.
        layers.sort_by_key(|(index, _)| **index);
        let reading = flex::Reading::capture(
            &self.items,
            layers.iter().map(|(_, layer)| layer),
            &flow.scene,
        );
        let top = flow.block.y;
        let first = |index: usize| {
            let [column, row] = &self.areas[index];
            // A baseline item stands for its row before any other item.
            (row.start, !self.items[index].on_baseline(), column.start)
        };
        let leader = (0..self.items.len()).min_by_key(|&index| first(index));
        let mut baseline = None;
        for (&index, layer) in layers {
            let item = &self.items[index];
            let area = edges.area(&self.areas[index][1]);
            let height = if item.stretches() {
                item.stretched(area.end - area.start)
            } else {
                layer.height
            };
            let free = area.end - area.start - height - item.vertical();
            let y = top + area.start + item.offset(free, shims[index], false);
            if leader == Some(index) {
                baseline = Some(y + layer.baseline(item, height));
            }
            let first = flow.scene.items.len();
            item.paint(&mut flow.scene, y, height);
            atomic::append(&mut flow.scene, layer.scene, 0., y);
            item.close(&mut flow.scene, first);
        }
        reading.restore(&mut flow.scene);
        flow.block.y = top + used;
        flow.atomic.first_baseline = self.previous.or(baseline);
        flow.atomic.baseline = baseline;
    }
}
