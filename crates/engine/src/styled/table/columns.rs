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
        Length::Percent(percent) => track.set_percent(percent),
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

    pub fn constrain(&self, tracks: &mut [Track], fixed: bool) {
        self.constraints(fixed, |index, wish| tracks[index].meet(wish));
    }

    /// A group without children is itself a column. With children only
    /// an absolute width in automatic layout can supply a missing width.
    fn constraints(&self, fixed: bool, mut apply: impl FnMut(usize, Track)) {
        #[derive(Clone, Copy)]
        enum Column {
            Implicit,
            Automatic,
            Declared,
        }
        let mut columns = vec![Column::Implicit; self.count];
        for layer in &self.tracks {
            // Preserve an empty layer for its anchor without letting its
            // width become a constraint on the following column.
            if layer.range.is_empty() {
                continue;
            }
            let index = layer.range.start;
            columns[index] = if layer.owner.style.width() == Length::Auto {
                Column::Automatic
            } else {
                Column::Declared
            };
            apply(index, declared(layer.owner.style));
        }
        for layer in &self.groups {
            let wish = declared(layer.owner.style);
            for index in layer.range.clone() {
                match columns[index] {
                    Column::Implicit => apply(index, wish),
                    Column::Automatic if !fixed && wish.fixed => apply(index, wish),
                    _ => {}
                }
            }
        }
    }

    /// Empty, unsized columns under a span do not introduce extra gaps.
    /// Map all ranges together before collapsed borders and paint see them.
    pub fn compact(&mut self, groups: &mut [Group<'_>], columns: usize) -> usize {
        // Each position comes from a column box, a cell or an already
        // charged span slot. One prefix count per column avoids a dense
        // row-by-column grid even for a large rowspan.
        let mut offsets = vec![0; columns.max(self.count) + 1];
        self.constraints(false, |index, wish| {
            if wish.max > 0. || wish.percent > 0. {
                offsets[index + 1] = 1;
            }
        });
        let cells = groups.iter().flat_map(|g| &g.rows).flat_map(|r| &r.cells);
        for cell in cells {
            offsets[cell.span.column + 1] = 1;
        }
        for i in 1..offsets.len() {
            offsets[i] += offsets[i - 1];
        }
        for layer in self.groups.iter_mut().chain(&mut self.tracks) {
            layer.range = offsets[layer.range.start]..offsets[layer.range.end];
        }
        self.count = offsets[self.count];
        let rows = groups.iter_mut().flat_map(|g| &mut g.rows);
        for cell in rows.flat_map(|row| &mut row.cells) {
            let span = &mut cell.span;
            let first = offsets[span.column];
            span.wide = span.columns > 1;
            span.columns = offsets[span.end()] - first;
            span.column = first;
        }
        offsets[columns].max(self.count)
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
