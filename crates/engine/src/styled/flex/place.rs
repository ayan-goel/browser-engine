use super::*;
use crate::css::Edges;

impl ItemBox<'_> {
    fn inset(&self) -> Edges<f64> {
        self.edge.map_or(Edges::all(0.), InlineBox::inset)
    }

    fn margin(&self) -> Edges<f64> {
        self.edge.map_or(Edges::all(0.), InlineBox::margin)
    }

    fn vertical(&self) -> f64 {
        let inset = self.inset();
        let margin = self.margin();
        inset.top + inset.bottom + margin.top + margin.bottom
    }

    pub(super) fn open(&mut self, flow: &mut Flow<'_>, style: &Computed) -> Block {
        let mut block = Block::viewport(self.width);
        block.line_height = style.line_height;
        block.x = self.x;
        block.y = flow.block.y + self.margin().top + self.inset().top;
        self.first = flow.scene.items.len();
        // A definite single-line cross size can resolve percentage
        // children now. An auto line can only stretch decoration later.
        block.height = self.height.or_else(|| {
            flow.block
                .height
                .map(|h| self.tall.fit((h - self.vertical()).max(0.)))
        });
        if flow.atomic.probe.is_none() {
            flow.atomic.first_baseline = None;
            if let Some(edge) = self.edge {
                edge.locate(&mut flow.scene, block.y - self.inset().top);
            }
        }
        block
    }

    pub(super) fn outer_height(&self, block: &Block, top: f64) -> f64 {
        let content = block.height.unwrap_or_else(|| {
            if let Some(pic) = self.image {
                self.width * f64::from(pic.height) / f64::from(pic.width)
            } else {
                block.y - top - self.margin().top - self.inset().top
            }
        });
        self.tall.fit(content).max(0.) + self.vertical()
    }

    fn paint(&self, scene: &mut Scene, top: f64, line: f64) -> Option<f64> {
        let edge = self.edge?;
        let inset = edge.inset();
        let height = self
            .height
            .unwrap_or_else(|| self.tall.fit((line - self.vertical()).max(0.)));
        let rect = Rect {
            x: self.x - inset.left,
            y: top + edge.margin().top,
            width: self.width + inset.left + inset.right,
            height: height + inset.top + inset.bottom,
        };
        // Transparent links own the entire stretched border box.
        boxes::paint_edges(
            scene,
            scene.items.len(),
            rect,
            edge.style,
            edge.style.border_width,
            edge.link,
        );
        if let Some(picture) = self.image
            && self.width > 0.
            && height > 0.
        {
            scene.items.push(Item {
                bounds: Rect {
                    x: self.x,
                    y: rect.y + inset.top,
                    width: self.width,
                    height,
                },
                clip: None,
                link: edge.link,
                paint: Paint::Image {
                    index: picture.index,
                },
            });
        }
        let bottom = rect.y + rect.height;
        scene.height = scene.height.max(bottom);
        Some(bottom)
    }
}

impl Cursor<'_> {
    pub(super) fn finish(&self, flow: &mut Flow<'_>) {
        let line = flow
            .block
            .height
            .unwrap_or_else(|| self.heights.fit(self.natural));
        let top = flow.block.y;
        flow.block.y += line;
        let scene = &mut flow.scene;
        let mut baseline = self.baseline;
        if let [item] = self.items.as_slice() {
            // A single layer needs no scratch copy at each nesting level.
            // Put decoration before its descendants, after prior siblings.
            let end = scene.items.len();
            baseline = baseline.or(item.paint(scene, top, line));
            scene.items[item.first..].rotate_left(end - item.first);
        } else if let Some(first) = self.items.first() {
            // Interleave multiple layers in one pass. Negative margins
            // can cause later items to overlap earlier descendants.
            let end = scene.items.len();
            let mut content = scene.items.split_off(first.first).into_iter();
            for (i, item) in self.items.iter().enumerate() {
                let bottom = item.paint(scene, top, line);
                if i == 0 {
                    baseline = baseline.or(bottom);
                }
                let next = self.items.get(i + 1).map_or(end, |i| i.first);
                scene.items.extend(content.by_ref().take(next - item.first));
            }
        }
        flow.atomic.first_baseline = self.previous.or(baseline);
        flow.atomic.baseline = baseline;
    }
}
