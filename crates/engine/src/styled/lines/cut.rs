//! Shorten text that a box cuts off, so that a mark shows more was there.
use super::*;

const MARK: char = '\u{2026}';

/// End the text of these items at `right` with an ellipsis. Without room
/// for all of it, the line keeps what fits before the mark. `always` adds
/// the mark even to a line that fits, since later lines are gone.
pub(super) fn shorten(flow: &mut Flow<'_>, first: usize, right: f64, always: bool) {
    let measure = flow.measure;
    let scene = &mut flow.scene;
    let ends = |item: &Item| item.bounds.x + item.bounds.width;
    let over = scene.items[first..]
        .iter()
        .any(|item| matches!(item.paint, Paint::Text { .. }) && ends(item) > right + 0.01);
    if !over && !always {
        return;
    }
    // The mark follows the last text that starts early enough to keep it.
    let mut last = None;
    for (at, item) in scene.items.iter().enumerate().skip(first) {
        if let Paint::Text { run, .. } = item.paint {
            let width = measure("\u{2026}", scene.runs[run].font);
            if item.bounds.x + width <= right || last.is_none() {
                last = Some((at, run, width));
            }
        }
    }
    let Some((at, run, width)) = last else { return };
    let text = &mut scene.runs[run];
    let natural = measure(&text.text, text.font);
    // Letter and word spacing stretch the advance of the run evenly enough.
    let stretch = if natural > 0. {
        text.width / natural
    } else {
        1.
    };
    let room = right - text.x - width;
    let ends: Vec<_> = text.text.char_indices().map(|(i, _)| i).collect();
    let fits = |end: usize| measure(&text.text[..end], text.font) * stretch <= room;
    let kept = if text.x + text.width + width <= right {
        text.text.len()
    } else {
        let count = ends.partition_point(|&end| fits(end));
        count.checked_sub(1).map_or(0, |i| ends[i])
    };
    let mut kept = text.text[..kept].trim_end().to_owned();
    let used = measure(&kept, text.font) * stretch;
    kept.push(MARK);
    text.text = kept;
    text.width = used + width;
    let end = text.x + text.width;
    scene.items[at].bounds.width = scene.runs[run].width;
    for item in &mut scene.items[at + 1..] {
        match item.paint {
            // Text past the mark is gone, for search and copying as well.
            Paint::Text { run, .. } if item.bounds.x >= end - 0.01 => {
                let run = &mut scene.runs[run];
                run.text.clear();
                run.width = 0.;
                item.bounds.width = 0.;
            }
            _ => {}
        }
    }
}

/// Where a line begins, so that one past the limit can be taken back.
pub(super) struct Mark {
    items: usize,
    runs: usize,
    y: f64,
    height: f64,
}

impl Mark {
    pub fn new(flow: &Flow<'_>) -> Self {
        Self {
            items: flow.scene.items.len(),
            runs: flow.scene.runs.len(),
            y: flow.block.y,
            height: flow.scene.height,
        }
    }

    pub fn first(&self) -> usize {
        self.items
    }

    pub fn undo(self, flow: &mut Flow<'_>) {
        flow.scene.items.truncate(self.items);
        flow.scene.runs.truncate(self.runs);
        flow.block.y = self.y;
        flow.scene.height = self.height;
    }
}
