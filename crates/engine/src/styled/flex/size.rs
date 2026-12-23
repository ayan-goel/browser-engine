use super::*;
use crate::css::{Basis, Content};

impl AsMut<line::Flexible> for ItemBox<'_> {
    fn as_mut(&mut self) -> &mut line::Flexible {
        &mut self.main
    }
}

impl ItemBox<'_> {
    fn auto_margins(&self) -> usize {
        self.edge.map_or(0, |edge| {
            let margin = edge.style.margin();
            usize::from(margin.left == Length::Auto) + usize::from(margin.right == Length::Auto)
        })
    }

    // The automatic minimum is the content floor, capped by a definite
    // size or maximum but never by the flex basis. An explicit minimum
    // replaces it. Keep the base unlimited, since shrinking weighs by it.
    pub(super) fn measure(&mut self, content: Widths, parent: &Block) {
        let basis = Some(parent.width);
        let natural = content.preferred.max(content.minimum);
        let (base, cap) = self.edge.map_or((natural, None), |edge| {
            let width = edge.style.content_width(basis);
            let base = match edge.style.flex().basis {
                Basis::Auto => width,
                Basis::Content => None,
                Basis::Size(length) => {
                    let size = (length.pixels(basis), None);
                    edge.style.content_size(basis, size).0
                }
            };
            (base.unwrap_or(natural), width)
        });
        self.main.base = base;
        self.main.maximum = self.wide.max;
        self.main.minimum = if self.edge.is_none_or(|e| e.style.auto_min_width()) {
            let cap = cap.unwrap_or(f64::INFINITY);
            content.minimum.min(cap).min(self.wide.max)
        } else {
            self.wide.min
        };
    }

    // A flex base size bounds the intrinsic contribution of an item that
    // cannot grow, or cannot shrink. Percentages have no basis here.
    pub(super) fn contribution(&self, content: Widths) -> Widths {
        let Some(edge) = self.edge else {
            return content;
        };
        let width = edge.style.intrinsic_width();
        let mut preferred = width.unwrap_or(content.preferred.max(content.minimum));
        let floor = content.minimum.min(preferred);
        let mut minimum = if self.replaced {
            limits::replaced_minimum(edge.style, floor)
        } else {
            floor
        };
        let base = match edge.style.flex().basis {
            Basis::Size(Length::Px(size)) => {
                let size = (Some(size), None);
                edge.style.content_size(Some(0.), size).0
            }
            _ => None,
        }
        .unwrap_or(preferred);
        if self.main.grow == 0. {
            preferred = preferred.min(base);
        }
        if self.main.shrink == 0. {
            preferred = preferred.max(base);
            minimum = minimum.max(base);
        }
        if edge.style.auto_min_width() {
            preferred = preferred.max(floor);
        }
        // The container measures what each item can finally occupy.
        let limits = edge.style.width_range(None);
        Widths {
            preferred: limits.fit(preferred),
            minimum: limits.fit(minimum),
        }
    }

    pub(super) fn extra(&self) -> f64 {
        self.edge.map_or(0., |e| e.left() + e.right())
    }
}

pub(super) fn distribute(items: &mut [ItemBox<'_>], parent: &Block, gap: f64, content: Content) {
    let gaps = gap * items.len().saturating_sub(1) as f64;
    let space = parent.width - gaps - items.iter().map(ItemBox::extra).sum::<f64>();
    line::resolve(items, space);
    let mut free = space;
    for item in items.iter_mut() {
        item.width = item.main.used;
        free -= item.width;
    }
    // Rounding after a full distribution must not nudge aligned items.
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
