use super::*;

impl ItemBox<'_> {
    fn auto_margins(&self) -> usize {
        self.edge.map_or(0, |edge| {
            let margin = edge.style.margin();
            usize::from(margin.left == Length::Auto) + usize::from(margin.right == Length::Auto)
        })
    }

    pub(super) fn basis(&self, content: Widths, parent: &Block, measuring: bool) -> Widths {
        let Some(edge) = self.edge else {
            return content;
        };
        let width = if measuring {
            // A percentage cannot feed back into its own intrinsic basis.
            match edge.style.width() {
                Length::Px(px) => Some(px),
                _ => None,
            }
        } else {
            parent.dimensions(edge.style).0
        };
        let preferred = width.unwrap_or(content.preferred.max(content.minimum));
        Widths {
            preferred,
            minimum: content.minimum.min(preferred),
        }
    }

    pub(super) fn extra(&self) -> f64 {
        self.edge.map_or(0., |e| e.left() + e.right())
    }
}

pub(super) fn distribute(items: &mut [ItemBox<'_>], parent: &Block) {
    let space = parent.width - items.iter().map(ItemBox::extra).sum::<f64>();
    let total = items.iter().map(|i| i.widths.preferred).sum::<f64>();
    let factor = if total > space && total.is_finite() {
        shrink(items, space, total)
    } else {
        1.
    };
    let margins = items.iter().map(ItemBox::auto_margins).sum::<usize>();
    let auto = (space - total).max(0.) / margins.max(1) as f64;
    let mut x = parent.x;
    for item in items {
        let width = (item.widths.preferred * factor).max(item.widths.minimum);
        if let Some(edge) = item.edge {
            if edge.style.margin().left == Length::Auto {
                x += auto;
            }
            item.x = x + edge.left();
            x += item.extra();
            if edge.style.margin().right == Length::Auto {
                x += auto;
            }
        } else {
            item.x = x;
        }
        item.width = width;
        x += width;
    }
}

// The default shrink factor is one. Freeze the largest minimum/base
// ratios first. Sorting once avoids rescanning a wide row after each
// freeze and leaves placement in source order even on overflow.
fn shrink(items: &[ItemBox<'_>], mut space: f64, mut total: f64) -> f64 {
    let mut limits: Vec<_> = items
        .iter()
        .map(|i| i.widths)
        .filter(|w| w.preferred > 0.)
        .collect();
    let ratio = |w: &Widths| w.minimum / w.preferred;
    limits.sort_unstable_by(|a, b| ratio(b).total_cmp(&ratio(a)));
    for w in limits {
        if total <= 0. || space <= 0. {
            return 0.;
        }
        let scale = (space / total).min(1.);
        if scale >= ratio(&w) {
            return scale;
        }
        space -= w.minimum;
        total -= w.preferred;
    }
    0.
}
