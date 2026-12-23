use super::*;
use crate::css::Content;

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
            edge.style.intrinsic_width()
        } else {
            edge.style.content_width(Some(parent.width))
        };
        let preferred = width.unwrap_or(content.preferred.max(content.minimum));
        let minimum = content.minimum.min(preferred);
        if measuring {
            // A container measures the limited contribution of each item.
            let limits = edge.style.width_range(None);
            let minimum = if self.replaced {
                limits::replaced_minimum(edge.style, minimum)
            } else {
                minimum
            };
            return Widths {
                preferred: limits.fit(preferred),
                minimum: limits.fit(minimum),
            };
        }
        // Keep the unlimited basis, since shrink factors scale by it. An
        // explicit minimum replaces the automatic content floor.
        Widths {
            preferred,
            minimum: if edge.style.auto_min_width() {
                minimum.min(self.wide.max)
            } else {
                self.wide.min
            },
        }
    }

    fn limit(&self, width: f64) -> f64 {
        width.min(self.wide.max).max(self.widths.minimum)
    }

    pub(super) fn extra(&self) -> f64 {
        self.edge.map_or(0., |e| e.left() + e.right())
    }
}

pub(super) fn distribute(items: &mut [ItemBox<'_>], parent: &Block, gap: f64, content: Content) {
    let gaps = gap * items.len().saturating_sub(1) as f64;
    let space = parent.width - gaps - items.iter().map(ItemBox::extra).sum::<f64>();
    let total = items
        .iter()
        .map(|i| i.limit(i.widths.preferred))
        .sum::<f64>();
    let factor = if total > space && total.is_finite() {
        shrink(items, space)
    } else {
        1.
    };
    let mut free = space;
    for item in items.iter_mut() {
        item.width = item.limit(item.widths.preferred * factor);
        free -= item.width;
    }
    // Rounding after a full shrink must not nudge aligned items.
    if free.abs() <= space.abs() * 1e-12 {
        free = 0.;
    }
    // Automatic margins take positive space before any distribution. On
    // overflow they are zero and alignment sees the whole deficit.
    let margins = items.iter().map(ItemBox::auto_margins).sum::<usize>();
    let mut auto = 0.;
    if margins > 0 && free > 0. {
        auto = std::mem::take(&mut free) / margins as f64;
    }
    let spacing = justify::Spacing::new(content, free, items.len());
    let mut x = parent.x + spacing.start;
    for item in items {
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
        x += item.width + gap + spacing.between;
    }
}

struct Event {
    ratio: f64,
    basis: f64,
    limit: f64,
    joins: bool,
}

// The default shrink factor is one. Lower a common factor from there and
// handle each limit where it takes effect. A maximum holds its item until
// the factor reaches it. A minimum then freezes that item for good. The
// total is monotonic, so this reaches the same sizes as repeated freezing.
// Sorting at most two events per item avoids rescanning a wide row.
fn shrink(items: &[ItemBox<'_>], mut space: f64) -> f64 {
    let mut total = 0.;
    let mut events = Vec::with_capacity(items.len());
    for item in items {
        let basis = item.widths.preferred;
        let minimum = item.widths.minimum;
        let held = item.limit(basis);
        if basis <= 0. || basis < minimum || held < basis && held <= minimum {
            // No factor in range can move this item.
            space -= held;
            continue;
        }
        if held < basis {
            space -= held;
            events.push(Event {
                ratio: held / basis,
                basis,
                limit: held,
                joins: true,
            });
        } else {
            total += basis;
        }
        events.push(Event {
            ratio: minimum / basis,
            basis,
            limit: minimum,
            joins: false,
        });
    }
    events.sort_unstable_by(|a, b| b.ratio.total_cmp(&a.ratio));
    for event in events {
        if total > 0. && space > 0. {
            let factor = (space / total).min(1.);
            if factor >= event.ratio {
                return factor;
            }
        }
        if event.joins {
            space += event.limit;
            total += event.basis;
        } else {
            space -= event.limit;
            total -= event.basis;
        }
    }
    0.
}
