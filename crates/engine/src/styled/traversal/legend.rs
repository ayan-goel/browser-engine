//! The title of a form group sits on the group's own top border.
use super::*;

/// A legend whose group starts at the same place on the page.
pub(in crate::styled) struct Legend {
    // Outer top edge and the first of its items in the scene.
    y: f64,
    first: usize,
    left: f64,
    // Top border and padding of the group.
    border: f64,
    padding: f64,
}

impl Legend {
    /// Lift the first legend of a group over the border and padding that
    /// the group has already left behind.
    #[inline(never)]
    pub fn open<'a>(
        input: &Input<'a>,
        id: NodeId,
        group: &Computed,
        pending: &[Visit<'a>],
        flow: &mut Flow<'a>,
    ) -> Option<Self> {
        let parent = input.doc.get(id)?.parent?;
        let named = matches!(&input.doc.get(parent)?.kind,
            NodeKind::Element { name, .. } if name == "fieldset");
        // Another formatter may own the group's box, such as a flex row.
        // The legend then stays an ordinary block inside it.
        let ordinary = matches!(group.display, Display::Block | Display::FlowRoot)
            && group.float() == Float::None
            && input
                .styles
                .get(&parent)
                .is_some_and(|s| std::ptr::eq(s, group));
        if !named || !ordinary {
            return None;
        }
        let start = opened(pending)?;
        let inset = InlineBox::new(flow, group, None, None).inset();
        let own = start.top == flow.block.y && start.left + inset.left == flow.block.x;
        own.then(|| {
            flow.block.y -= inset.top;
            Self {
                y: flow.block.y,
                first: flow.scene.items.len(),
                left: flow.block.x,
                border: group.border_width.top,
                padding: inset.top - group.border_width.top,
            }
        })
    }

    /// Center the border on the finished legend and continue below it.
    pub fn close(self, pending: &mut [Visit<'_>], flow: &mut Flow<'_>) {
        flow.block.gap();
        let height = flow.block.y - self.y;
        flow.block.y = self.y + height.max(self.border) + self.padding;
        let ends = flow.scene.items[self.first..].iter();
        let right = ends
            .filter(|item| {
                matches!(
                    item.paint,
                    Paint::Text { .. } | Paint::Image { .. } | Paint::FittedImage { .. }
                )
            })
            .map(|item| item.bounds.x + item.bounds.width)
            .fold(self.left, f64::max);
        let found = pending.iter_mut().rev().find_map(|visit| match visit {
            Visit::Close(start, ..) => Some(start),
            _ => None,
        });
        if let Some(start) = found {
            start.y += ((height - self.border) / 2.).max(0.);
            if right > self.left {
                // Match the two pixels of padding that a legend has.
                start.gap = Some([self.left as f32, right as f32 + 2.]);
            }
        }
    }
}

fn opened<'s>(pending: &'s [Visit<'_>]) -> Option<&'s BoxStart> {
    pending.iter().rev().find_map(|visit| match visit {
        Visit::Close(start, ..) => Some(start),
        _ => None,
    })
}

impl BoxStart {
    /// Leave the top border open where the legend covers it.
    pub(in crate::styled) fn part(&self, scene: &mut Scene, rect: Rect, border: f64) {
        let Some([left, right]) = self.gap.map(|gap| gap.map(f64::from)) else {
            return;
        };
        let is_top = |r: Rect| r.y == rect.y && r.height == border && r.width == rect.width;
        let items = &mut scene.items;
        let Some(index) = (self.first..items.len()).find(|&index| {
            let item = &items[index];
            item.clip.map_or(is_top(item.bounds), is_top)
        }) else {
            return self.part_ring(scene, rect, [left, right], border);
        };
        let mut after = items[index];
        let end = rect.x + rect.width;
        let resize = |item: &mut Item, x: f64, width: f64| {
            let area = item.clip.as_mut().unwrap_or(&mut item.bounds);
            (area.x, area.width) = (x, width.max(0.));
        };
        resize(&mut items[index], rect.x, left - rect.x);
        resize(&mut after, right.min(end), end - right);
        items.insert(index + 1, after);
    }

    // Equal rounded edges are one ring. Draw it three times around the gap.
    fn part_ring(&self, scene: &mut Scene, rect: Rect, [left, right]: [f64; 2], border: f64) {
        let ring = |item: &Item| matches!(item.paint, Paint::Rim { .. }) && item.bounds == rect;
        let Some(index) = scene.items[self.first..].iter().position(ring) else {
            return;
        };
        let index = self.first + index;
        let end = rect.x + rect.width;
        let clips = [(rect.x, left, 0.), (left, right, border), (right, end, 0.)];
        let parts = clips.map(|(from, to, skip)| Item {
            clip: Some(Rect {
                x: from,
                y: rect.y + skip,
                width: (to.min(end) - from).max(0.),
                height: rect.height - skip,
            }),
            ..scene.items[index]
        });
        scene.items.splice(index..=index, parts);
    }
}
