use crate::{Failure, HitRegion, RasterFrame, Window, local_target};
use engine::layout::Scene;

/// Every visible item, as v2 has always reported them.
pub(super) fn all(scene: &Scene, window: Window) -> Result<Vec<HitRegion>, Failure> {
    collect(scene, window, |_, _| true)
}

/// Keep an inert region only where it covers an earlier link. Elsewhere a
/// hit test already finds nothing, and dense text would spend the budget.
pub(super) fn blocking(scene: &Scene, window: Window) -> Result<Vec<HitRegion>, Failure> {
    collect(scene, window, |earlier, hit| {
        hit.target.is_some()
            || earlier.iter().any(|link| {
                link.target.is_some()
                    && link.left < hit.right
                    && hit.left < link.right
                    && link.top < hit.bottom
                    && hit.top < link.bottom
            })
    })
}

fn collect(
    scene: &Scene,
    window: Window,
    keep: impl Fn(&[HitRegion], &HitRegion) -> bool,
) -> Result<Vec<HitRegion>, Failure> {
    // Intersect the item clip first. Rounding each half-open edge this way
    // selects the same pixel centers as CPU paint, including at shared edges.
    // Round in document rows, then subtract the integer offset, as paint does.
    let edge = |v: f64, limit: u16| (v - 0.5).ceil().clamp(0., f64::from(limit)) as u16;
    let start = f64::from(window.offset);
    let row = |v: f64| ((v - 0.5).ceil() - start).clamp(0., f64::from(window.height)) as u16;
    let mut hits = Vec::new();
    for item in &scene.items {
        let rect = item.visible();
        let top = row(rect.y);
        let bottom = row(rect.y + rect.height);
        let left = edge(rect.x, window.width);
        let right = edge(rect.x + rect.width, window.width);
        if left >= right || top >= bottom {
            continue;
        }
        let target = item
            .link
            .and_then(|index| scene.links.get(index))
            .filter(|value| local_target(value))
            .cloned();
        let hit = HitRegion {
            left,
            top,
            right,
            bottom,
            target,
        };
        if !keep(&hits, &hit) {
            continue;
        }
        if hits.len() == RasterFrame::MAX_HITS {
            return Err(Failure::Layout);
        }
        hits.push(hit);
    }
    Ok(hits)
}
