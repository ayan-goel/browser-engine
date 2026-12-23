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

pub(super) struct Block {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: Option<f64>,
    pub pending: f64,
    pub line_height: f64,
}

impl Block {
    pub fn viewport(width: f64) -> Self {
        Self {
            x: 0.,
            y: 0.,
            width,
            height: None,
            pending: 0.,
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

    pub fn gap(&mut self) {
        self.y += self.pending;
        self.pending = 0.;
    }
}

pub(super) struct BoxStart {
    first: usize,
    top: f64,
    bottom: f64,
    pub(super) outside: Rect,
    margin: f64,
}

impl BoxStart {
    pub fn open(
        parent: &mut Block,
        style: &Computed,
        scene: &Scene,
        (declared_width, height): (Option<f64>, Option<f64>),
    ) -> (Self, Block) {
        let width = parent.width;
        let length = |n| px(n, width).unwrap_or(0.);
        let m = style.margin();
        let p = style.padding();
        let b = style.border_width;
        // Opposing signs add. Like signs collapse to the larger magnitude.
        let a = parent.pending;
        let next = length(m.top);
        parent.y += a.max(next).max(0.) + a.min(next).min(0.);
        parent.pending = 0.;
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
        let outside = Rect {
            x: parent.x + offset,
            y: parent.y,
            width: inner + left + right,
            height: 0.,
        };
        let child = Block {
            x: outside.x + left,
            y: outside.y + top,
            width: inner,
            height,
            pending: 0.,
            line_height: style.line_height,
        };
        (
            Self {
                first: scene.items.len(),
                top: child.y,
                bottom,
                outside,
                margin: length(m.bottom),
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
        child.gap();
        // A marker alone reserves one line. A fixed height still controls
        // sibling placement while the overflow remains scrollable.
        if style.display == Display::ListItem
            && style.list_style_type != crate::css::ListStyleType::None
        {
            child.y = child.y.max(self.top + style.line_height);
        }
        let bottom = self.top + child.height.unwrap_or(child.y - self.top).max(0.) + self.bottom;
        parent.y = bottom;
        parent.pending = self.margin;
        // Fixed-height descendants may overflow. Keep that ink scrollable
        // without moving the following sibling away from its normal position.
        scene.height = scene.height.max(bottom).max(child.y);
        let rect = Rect {
            height: bottom - self.outside.y,
            ..self.outside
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
    // A transparent linked box still needs a hit region for its padding.
    // Avoid a second item for plain links whose text already owns its hits.
    if style.background & 255 == 0
        && b == crate::css::Edges::all(0.)
        && (link.is_none() || style.padding() == crate::css::Edges::all(Length::Px(0.)))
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
