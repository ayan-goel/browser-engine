use super::*;
use std::ops::Range;

#[derive(Default)]
pub(super) struct Columns<'a> {
    count: usize,
    groups: Vec<Layer<'a>>,
    tracks: Vec<Layer<'a>>,
}

pub(super) struct Layer<'a> {
    pub owner: Owner<'a>,
    pub range: Range<usize>,
}

/// The band of one ordered layer that defines a column.
pub(super) fn at<'l, 'a>(layer: &'l [Layer<'a>], column: usize) -> Option<&'l Layer<'a>> {
    let index = layer.partition_point(|band| band.range.end <= column);
    layer.get(index).filter(|band| band.range.contains(&column))
}

impl<'a> Columns<'a> {
    pub fn push(&mut self, entry: Entry<'a>, input: &Input<'a>) {
        let owner = entry.owner(input);
        if owner.style.display == Display::TableColumn {
            self.track(owner);
            return;
        }
        let start = self.count;
        for child in entry.children(input) {
            if child.role(input) == Some(Display::TableColumn) {
                self.track(child.owner(input));
            }
        }
        // An empty group covers one implicit column in the absence of spans.
        self.count = self.count.max(start + 1);
        self.groups.push(Layer {
            owner,
            range: start..self.count,
        });
    }

    fn track(&mut self, owner: Owner<'a>) {
        self.tracks.push(Layer {
            owner,
            range: self.count..self.count + 1,
        });
        self.count += 1;
    }

    pub fn count(&self) -> usize {
        self.count
    }

    // Explicit column minima precede spanning cells and group constraints.
    pub fn constrain(&self, tracks: &mut [size::Track]) {
        Self::apply(&self.tracks, tracks, 0.);
    }

    pub fn constrain_groups(&self, tracks: &mut [size::Track], gap: f64) {
        Self::apply(&self.groups, tracks, gap);
    }

    fn apply(layers: &[Layer<'_>], tracks: &mut [size::Track], gap: f64) {
        // Spread only the remaining deficit so wide cells keep their
        // measured floor.
        for layer in layers {
            let columns = &mut tracks[layer.range.clone()];
            let style = layer.owner.style;
            let declared = boxes::px(style.width(), 0.).unwrap_or_default();
            let wanted = style.width_range(None).fit(declared);
            let current: f64 = columns.iter().map(|c| c.min).sum();
            // A group's width includes the spacing between its columns.
            let inner = gap * (columns.len() - 1) as f64;
            let extra = (wanted - inner - current).max(0.) / columns.len() as f64;
            for column in columns {
                column.min += extra;
                column.max = column.max.max(column.min);
            }
        }
    }

    /// Groups first. Each list is ordered by disjoint column ranges.
    pub fn layers(&self) -> [&[Layer<'a>]; 2] {
        [&self.groups, &self.tracks]
    }

    // Emit group bands before track bands. The caller moves the combined
    // layer behind the row groups just once.
    pub fn paint(&self, flow: &mut Flow<'_>, widths: &[f64], top: f64) {
        // Both sets of ranges are ordered and disjoint within their layer.
        for layer in [&self.groups, &self.tracks] {
            let mut next = 0;
            let mut x = flow.block.x;
            for band in layer {
                x += widths[next..band.range.start].iter().sum::<f64>();
                let width = widths[band.range.clone()].iter().sum();
                let bounds = Rect {
                    x,
                    y: top,
                    width,
                    height: flow.block.y - top,
                };
                if let Some(key) = band.owner.anchor {
                    flow.scene.anchors.insert(key.clone(), top);
                }
                boxes::background(&mut flow.scene, bounds, band.owner.style, band.owner.link);
                x += width;
                next = band.range.end;
            }
        }
    }
}
