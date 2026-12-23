use super::*;

impl State {
    pub fn place(&mut self, scene: &mut Scene, x: f64, y: f64) {
        // Fitting can clone candidate spans, but only final line emission
        // consumes their scenes, once in inline order.
        let child = self.ready.pop_front().expect("one scene per atomic span");
        append(scene, child, x, y);
    }
}

pub(in crate::styled) fn append(scene: &mut Scene, mut child: Scene, x: f64, y: f64) {
    let first = scene.runs.len();
    // The outer line or grid now owns the final static coordinates.
    // Only completed top-level layers acquire fixed ranges.
    let mut points = child.placement.into_origins();
    if !points.is_empty() {
        for point in &mut points {
            point.x += x;
            point.y += y;
        }
        join(scene.placement.origins_mut(), points);
    }
    scene.height = scene.height.max(y + child.height);
    // Preserve the inner-to-outer addition order for fractional offsets.
    // A shared origin needs no coordinate walk, even for a large subtree.
    let moved = x != 0. || y != 0.;
    if moved {
        for run in &mut child.runs {
            run.x += x;
            run.y += y;
        }
    }
    // Only text indices are local. Count earlier runs before joining the
    // buffers, even when decorations put items out of run order.
    if moved || first != 0 {
        for item in &mut child.items {
            item.bounds.x += x;
            item.bounds.y += y;
            if let Some(clip) = &mut item.clip {
                clip.x += x;
                clip.y += y;
            }
            if let Paint::Text { run, .. } | Paint::StretchedText { run, .. } = &mut item.paint {
                *run += first;
            }
        }
    }
    join(&mut scene.runs, child.runs);
    join(&mut scene.items, child.items);

    // The source plan assigned one owner per ID. Its final child position
    // must replace any provisional inline coordinate in the parent. Merge
    // the smaller tree so a wrapper cannot rebuild every descendant key.
    if child.anchors.len() > scene.anchors.len() {
        if y != 0. {
            for top in child.anchors.values_mut() {
                *top += y;
            }
        }
        for (id, top) in mem::replace(&mut scene.anchors, child.anchors) {
            scene.anchors.entry(id).or_insert(top);
        }
    } else {
        for (id, top) in child.anchors {
            scene.anchors.insert(id, top + y);
        }
    }
}

fn join<T>(parent: &mut Vec<T>, mut child: Vec<T>) {
    // A lone child can donate its storage outright. With a small prefix,
    // rotating costs one move but keeps spare capacity across outer levels.
    if parent.is_empty() {
        *parent = child;
    } else if child.len() > parent.len() && child.len() > parent.capacity() - parent.len() {
        let prefix = parent.len();
        child.append(parent);
        child.rotate_right(prefix);
        *parent = child;
    } else {
        parent.append(&mut child);
    }
}
