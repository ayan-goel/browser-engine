use super::*;
use crate::css::Edges;

impl ItemBox<'_> {
    fn inset(&self) -> Edges<f64> {
        self.edge.map_or(Edges::all(0.), InlineBox::inset)
    }

    pub(super) fn margin(&self) -> Edges<f64> {
        self.edge.map_or(Edges::all(0.), InlineBox::margin)
    }

    pub fn vertical(&self) -> f64 {
        let inset = self.inset();
        let margin = self.margin();
        inset.top + inset.bottom + margin.top + margin.bottom
    }

    pub fn open(
        &mut self,
        flow: &mut Flow<'_>,
        style: &Computed,
        top: f64,
        line: Option<f64>,
    ) -> Block {
        let mut block = Block::viewport(self.width);
        block.line_height = style.line_height;
        block.x = self.x;
        block.y = top + self.margin().top + self.inset().top;
        self.first = flow.scene.items.len();
        // A definite single-line cross size can resolve percentage
        // children now. An auto line can only stretch decoration later.
        // Items that never stretch keep their automatic content height.
        block.height = self.height.or_else(|| {
            let line = line.filter(|_| self.stretches())?;
            Some(self.tall.fit((line - self.vertical()).max(0.)))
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
        self.content_height(block, top) + self.vertical()
    }

    pub(super) fn content_height(&self, block: &Block, top: f64) -> f64 {
        let height = block
            .height
            .unwrap_or_else(|| self.natural_height(block, top));
        self.tall.fit(height).max(0.)
    }

    pub(super) fn natural_height(&self, block: &Block, top: f64) -> f64 {
        if let Some(edge) = self.edge
            && let Some(ratio) = aspect::Ratio::for_box(
                edge.style,
                edge.basis,
                self.image.is_some_and(|pic| pic.natural.ratio.is_some()),
            )
        {
            let height = ratio.height(self.width);
            if !self.replaced && aspect::content_floor(edge.style) {
                return height.max(block.y - top - self.margin().top - self.inset().top);
            }
            return height;
        }
        let content = {
            if let Some(pic) = self.image {
                pic.natural.height_at(self.width)
            } else {
                block.y - top - self.margin().top - self.inset().top
            }
        };
        content.max(0.)
    }

    pub fn stretched(&self, line: f64) -> f64 {
        self.height
            .unwrap_or_else(|| self.tall.fit((line - self.vertical()).max(0.)))
    }

    /// Fade a finished item. Tables fade in their own wrapper.
    pub fn close(&self, scene: &mut Scene, first: usize) {
        if let Some(edge) = self.edge {
            group::close(scene, first, edge.style);
        }
    }

    // The caller supplies the used content height, already stretched where
    // alignment asks for it, and the item's outer top edge.
    pub(super) fn border_box(&self, top: f64, height: f64) -> Rect {
        let inset = self.inset();
        Rect {
            x: self.x - inset.left,
            y: top + self.margin().top,
            width: self.width + inset.left + inset.right,
            height: height + inset.top + inset.bottom,
        }
    }

    /// Clip the item's contents, which occupy the scene from `first`.
    pub(super) fn confine(&self, scene: &mut Scene, first: usize, top: f64, height: f64) {
        if let Some(edge) = self.edge {
            boxes::confine(scene, first, self.border_box(top, height), edge.style);
        }
    }

    pub(super) fn paint(&self, scene: &mut Scene, top: f64, height: f64, dx: f64) -> Option<f64> {
        let edge = self.edge?;
        let inset = edge.inset();
        let mut rect = self.border_box(top, height);
        rect.x += dx;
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
            && !edge.style.hidden()
        {
            let bounds = Rect {
                x: self.x + dx,
                y: rect.y + inset.top,
                width: self.width,
                height,
            };
            scene.items.push(Item {
                bounds,
                clip: None,
                link: edge.link,
                paint: picture.shown.paint(edge.style, bounds),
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
            let height = item.stretched(line);
            item.confine(scene, item.first, top, height);
            baseline = baseline.or(item.paint(scene, top, height, 0.));
            scene.items[item.first..].rotate_left(end - item.first);
            item.close(scene, item.first);
        } else if let Some(first) = self.items.first() {
            // Interleave multiple layers in one pass. Negative margins
            // can cause later items to overlap earlier descendants.
            let end = scene.items.len();
            let mut content = scene.items.split_off(first.first).into_iter();
            for (i, item) in self.items.iter().enumerate() {
                let start = scene.items.len();
                let height = item.stretched(line);
                let bottom = item.paint(scene, top, height, 0.);
                if i == 0 {
                    baseline = baseline.or(bottom);
                }
                let next = self.items.get(i + 1).map_or(end, |i| i.first);
                let inside = scene.items.len();
                scene.items.extend(content.by_ref().take(next - item.first));
                item.confine(scene, inside, top, height);
                item.close(scene, start);
            }
        }
        flow.atomic.first_baseline = self.previous.or(baseline);
        flow.atomic.baseline = baseline;
    }
}
