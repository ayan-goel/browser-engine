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

/// What a column or group asks for, apart from its cells.
fn declared(style: &Computed) -> Track {
    let limits = style.width_range(None);
    let mut track = Track {
        min: limits.min,
        max: limits.min,
        ..Track::default()
    };
    match style.width() {
        Length::Px(px) => (track.max, track.fixed) = (limits.fit(px), true),
        Length::Percent(percent) => track.percent = percent.clamp(0., 100.),
        _ => {}
    }
    track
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

    /// A column's own width wins. Without one it takes the width of its
    /// group, which every such column gets in full.
    pub fn constrain(&self, tracks: &mut [Track]) {
        let mut own = vec![false; tracks.len()];
        for layer in &self.tracks {
            let index = layer.range.start;
            own[index] = layer.owner.style.width() != Length::Auto;
            tracks[index].meet(declared(layer.owner.style));
        }
        for layer in &self.groups {
            let wish = declared(layer.owner.style);
            for index in layer.range.clone().filter(|&index| !own[index]) {
                tracks[index].meet(wish);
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
