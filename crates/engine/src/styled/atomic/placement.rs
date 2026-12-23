use super::*;

impl State {
    pub fn place(&mut self, scene: &mut Scene, x: f64, y: f64) {
        // Fitting can clone candidate spans, but only final line emission
        // consumes their scenes, once in inline order.
        let child = self.ready.pop_front().expect("one scene per atomic span");
        append(scene, child, x, y);
    }
}

pub(in crate::styled) fn append(scene: &mut Scene, child: Scene, x: f64, y: f64) {
    let first = scene.runs.len();
    scene.height = scene.height.max(y + child.height);
    scene.runs.extend(child.runs.into_iter().map(|mut run| {
        run.x += x;
        run.y += y;
        run
    }));
    scene.items.extend(child.items.into_iter().map(|mut item| {
        item.bounds.x += x;
        item.bounds.y += y;
        if let Some(clip) = &mut item.clip {
            clip.x += x;
            clip.y += y;
        }
        if let Paint::Text { run, .. } = &mut item.paint {
            *run += first;
        }
        item
    }));
    // The source plan already selected one owner per ID and assigned
    // global link indices before any run-in could change paint order.
    for (id, top) in child.anchors {
        scene.anchors.insert(id, top + y);
    }
}
