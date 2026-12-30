use crate::{Failure, Grammar, HitRegion, Scale, Window};
use engine::layout::Scene;

/// Every visible item, as v2 has always reported them.
pub(super) fn all(scene: &Scene, window: Window) -> Result<Vec<HitRegion>, Failure> {
    collect(scene, window, Scale::ONE, Grammar::Fixture, |_, _| true)
}

/// Keep an inert region only where it covers an earlier link. Elsewhere a
/// hit test already finds nothing, and dense text would spend the budget.
pub(super) fn blocking(
    scene: &Scene,
    window: Window,
    scale: Scale,
) -> Result<Vec<HitRegion>, Failure> {
    collect(scene, window, scale, Grammar::Page, |earlier, hit| {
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
    scale: Scale,
    targets: Grammar,
    keep: impl Fn(&[HitRegion], &HitRegion) -> bool,
) -> Result<Vec<HitRegion>, Failure> {
    // Intersect the item clip first. Rounding each half-open edge this way
    // selects the same pixel centers as CPU paint, including at shared edges.
    // Round in document rows, then subtract the integer offset, as paint does.
    // Regions are frame pixels, so scale the page's edges first.
    let scale = scale.factor();
    let edge = |v: f64, limit: u16| (v * scale - 0.5).ceil().clamp(0., f64::from(limit)) as u16;
    let start = f64::from(window.offset);
    let row =
        |v: f64| ((v * scale - 0.5).ceil() - start).clamp(0., f64::from(window.height)) as u16;
    let mut hits = Hits {
        targets,
        list: vec![],
        bytes: 0,
    };
    for item in &scene.items {
        // A shadow sits behind its box and outside it, but takes no hit.
        if item.paint.inert() {
            continue;
        }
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
            .filter(|value| targets.names_target(value))
            .cloned();
        if !item.paint.curved() {
            let hit = HitRegion {
                left,
                top,
                right,
                bottom,
                target,
            };
            if keep(&hits.list, &hit) && !hits.push(hit)? {
                return Ok(hits.list);
            }
            continue;
        }
        // A ring has at most two intervals on a row. Only join identical
        // intervals within this one item to preserve reverse paint order.
        let mut previous: [Option<usize>; 2] = [None, None];
        for y in top..bottom {
            let center = (start + f64::from(y) + 0.5) / scale;
            for (slot, span) in previous
                .iter_mut()
                .zip(item.paint.spans(item.bounds, center))
            {
                let a = left.max(edge(span.start, window.width));
                let b = right.min(edge(span.end, window.width));
                if a >= b {
                    continue;
                }
                if let Some(i) = *slot
                    && let hit = &mut hits.list[i]
                    && (hit.bottom, hit.left, hit.right) == (y, a, b)
                {
                    hit.bottom += 1;
                    continue;
                }
                let hit = HitRegion {
                    left: a,
                    top: y,
                    right: b,
                    bottom: y + 1,
                    target: target.clone(),
                };
                if keep(&hits.list, &hit) {
                    *slot = Some(hits.list.len());
                    if !hits.push(hit)? {
                        return Ok(hits.list);
                    }
                }
            }
        }
    }
    Ok(hits.list)
}

/// Collected regions and what they cost on the wire, names included.
struct Hits {
    targets: Grammar,
    list: Vec<HitRegion>,
    bytes: usize,
}

impl Hits {
    /// False once the frame can hold no more.
    fn push(&mut self, hit: HitRegion) -> Result<bool, Failure> {
        let bytes = self.bytes + 10 + hit.target.as_ref().map_or(0, String::len);
        let fits = self.list.len() < self.targets.hits()
            && (self.targets == Grammar::Fixture || bytes <= self.targets.hit_bytes());
        if fits {
            self.bytes = bytes;
            self.list.push(hit);
            return Ok(true);
        }
        match self.targets {
            // A curved item can require multiple records. Refuse the entire
            // fixture on overflow rather than dropping a link or its blocker.
            Grammar::Fixture => Err(Failure::Layout),
            // Drawing a crowded page with fewer links beats drawing nothing.
            Grammar::Page => Ok(false),
        }
    }
}
