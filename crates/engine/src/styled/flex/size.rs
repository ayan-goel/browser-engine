use super::*;

impl AsMut<line::Flexible> for ItemBox<'_> {
    fn as_mut(&mut self) -> &mut line::Flexible {
        &mut self.main
    }
}

impl ItemBox<'_> {
    fn autos(&self, vertical: bool) -> (bool, bool) {
        self.edge.map_or((false, false), |edge| {
            let margin = edge.style.margin();
            if vertical {
                (margin.top == Length::Auto, margin.bottom == Length::Auto)
            } else {
                (margin.left == Length::Auto, margin.right == Length::Auto)
            }
        })
    }

    pub(super) fn main_autos(&self) -> (bool, bool) {
        self.autos(self.column)
    }

    pub(super) fn cross_autos(&self) -> (bool, bool) {
        self.autos(!self.column)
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

    // Heights add nothing to the widths of a column.
    pub(super) fn cross_contribution(&self, content: Widths) -> Widths {
        match self.edge {
            None => content,
            // An image or control was measured at its used size.
            Some(edge) if self.replaced => Widths::replaced(content.preferred, edge),
            Some(edge) => content.outer(edge),
        }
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

    // Fixed margins, borders and padding along the main axis.
    pub(super) fn extra(&self) -> f64 {
        if self.column {
            self.vertical()
        } else {
            self.edge.map_or(0., |e| e.left() + e.right())
        }
    }
}
