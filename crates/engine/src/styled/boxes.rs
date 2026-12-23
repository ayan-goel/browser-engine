use super::*;

pub(super) fn px(value: Length, basis: f64) -> Option<f64> {
    match value {
        Length::Px(n) => Some(n),
        Length::Percent(n) => Some(basis * (n / 100.)),
        Length::Calc {
            px,
            percent,
            nonnegative,
        } => {
            // A negative offset may become positive on resize. Clamp only
            // the used padding, preserving signed margins at every width.
            let value = (px + basis * (percent / 100.)).clamp(f64::MIN, f64::MAX);
            Some(if nonnegative { value.max(0.) } else { value })
        }
        Length::Auto => None,
    }
}

pub(super) fn fill(scene: &mut Scene, bounds: Rect, color: u32, link: Option<usize>) {
    if (color & 255 != 0 || link.is_some()) && bounds.width > 0. && bounds.height > 0. {
        scene.items.push(Item {
            bounds,
            clip: None,
            link,
            paint: Paint::Fill { color },
        });
    }
}

// A sum loses information when another signed margin joins an empty
// sibling chain. Keep both extremes until a box or line separates them.
#[derive(Default, Clone, Copy)]
struct Margins {
    positive: f64,
    negative: f64,
}

impl Margins {
    fn include(&mut self, value: f64) {
        self.positive = self.positive.max(value);
        self.negative = self.negative.min(value);
    }
}

pub(super) struct Block {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: Option<f64>,
    // None allows this box's own margins to adjoin until its first
    // line or block. An independent context always separates them.
    pending: Option<Margins>,
    pub line_height: f64,
}

impl Block {
    pub fn viewport(width: f64) -> Self {
        Self {
            x: 0.,
            y: 0.,
            width,
            height: None,
            pending: Some(Margins::default()),
            line_height: 0.,
        }
    }

    pub(super) fn dimensions(&self, style: &Computed) -> (Option<f64>, Option<f64>) {
        // An indefinite parent height cannot resolve a percentage height.
        let height = match style.height() {
            percent @ Length::Percent(_) => self.height.and_then(|h| px(percent, h)),
            value => px(value, 0.),
        };
        (px(style.width(), self.width), height)
    }

    pub fn next_y(&self) -> f64 {
        let gap = self.pending.unwrap_or_default();
        self.y + (gap.positive + gap.negative)
    }

    pub fn gap(&mut self) {
        self.y = self.next_y();
        self.pending = Some(Margins::default());
    }
}

pub(super) struct BoxStart {
    first: usize,
    top: f64,
    bottom: f64,
    pub left: f64,
    pub y: f64,
    width: f64,
}

impl BoxStart {
    pub fn open(
        parent: &mut Block,
        style: &Computed,
        scene: &Scene,
        (declared_width, height): (Option<f64>, Option<f64>),
        independent: bool,
    ) -> (Self, Block) {
        let width = parent.width;
        let length = |n| px(n, width).unwrap_or(0.);
        let m = style.margin();
        let p = style.padding();
        let b = style.border_width;
        // Leave the parent's cursor at the previous border edge until
        // close. An empty ordinary block can extend this same margin.
        parent
            .pending
            .get_or_insert_default()
            .include(length(m.top));
        let left = length(p.left) + b.left;
        let right = length(p.right) + b.right;
        let top = length(p.top) + b.top;
        let bottom = length(p.bottom) + b.bottom;
        let available = width - length(m.left) - length(m.right) - left - right;
        let inner = declared_width.unwrap_or(available).max(0.);
        let spare = (available - inner).max(0.);
        let offset = match (m.left, m.right) {
            (Length::Auto, Length::Auto) => spare / 2.,
            (Length::Auto, _) => spare,
            _ => length(m.left),
        };
        let x = parent.x + offset;
        let y = parent.next_y();
        let separated = independent || top > 0. || bottom > 0. || height.is_some_and(|h| h > 0.);
        let child = Block {
            x: x + left,
            y: y + top,
            width: inner,
            height,
            pending: separated.then(Margins::default),
            line_height: style.line_height,
        };
        (
            Self {
                first: scene.items.len(),
                top: child.y,
                bottom,
                left: x,
                y,
                width: inner + left + right,
            },
            child,
        )
    }

    pub fn close(
        self,
        mut child: Block,
        parent: &mut Block,
        style: &Computed,
        scene: &mut Scene,
        link: Option<usize>,
    ) {
        let margin = px(style.margin().bottom, parent.width).unwrap_or(0.);
        let marked = style.display.is_list_item()
            && style.list_style_type != crate::css::ListStyleType::None;
        if child.pending.is_none() && !marked {
            parent.pending.get_or_insert_default().include(margin);
            return;
        }
        // Finish the inner margin before measuring auto height. Only
        // the box's own bottom margin belongs to the following sibling.
        child.gap();
        if marked {
            child.y = child.y.max(self.top + style.line_height);
        }
        let bottom = self.top + child.height.unwrap_or(child.y - self.top).max(0.) + self.bottom;
        parent.y = bottom;
        let mut next = Margins::default();
        next.include(margin);
        parent.pending = Some(next);
        // Fixed-height descendants may overflow. Keep that ink scrollable
        // without moving the following sibling away from its normal position.
        scene.height = scene.height.max(bottom).max(child.y);
        let rect = Rect {
            x: self.left,
            y: self.y,
            width: self.width,
            height: bottom - self.y,
        };
        decorate(scene, self.first, rect, style, style.border_width, link);
    }
}

pub(super) fn decorate(
    scene: &mut Scene,
    first: usize,
    rect: Rect,
    style: &Computed,
    b: crate::css::Edges<f64>,
    link: Option<usize>,
) {
    // The principal box of a linked table or flow root owns gaps around
    // its children. Plain inline links can rely on the text hits alone.
    if style.background & 255 == 0
        && b == crate::css::Edges::all(0.)
        && (link.is_none()
            || (!style.display.is_flow_root()
                && !style.display.is_table()
                && style.padding() == crate::css::Edges::all(Length::Px(0.))))
    {
        return;
    }
    let bottom = rect.y + rect.height;
    // Auto block heights and sliced inline widths become final on close.
    // Keep each decoration below its descendants but above earlier siblings.
    let end = scene.items.len();
    fill(scene, rect, style.background, link);
    for edge in [
        Rect {
            height: b.top,
            ..rect
        },
        Rect {
            y: bottom - b.bottom,
            height: b.bottom,
            ..rect
        },
        Rect {
            width: b.left,
            y: rect.y + b.top,
            height: rect.height - b.top - b.bottom,
            ..rect
        },
        Rect {
            x: rect.x + rect.width - b.right,
            width: b.right,
            y: rect.y + b.top,
            height: rect.height - b.top - b.bottom,
        },
    ] {
        fill(scene, edge, style.border_color, link);
    }
    scene.items[first..].rotate_left(end - first);
}
