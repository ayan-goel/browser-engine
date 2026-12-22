pub(super) struct Viewport {
    width: f64,
    height: f64,
    // Integer steps keep repeated zoom-in/zoom-out round trips exact.
    tenths: u8,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            width: 0.,
            height: 0.,
            tenths: 10,
        }
    }
}

impl Viewport {
    pub fn zoom(&self) -> f64 {
        f64::from(self.tenths) / 10.
    }

    pub fn width(&self) -> f64 {
        self.width / self.zoom()
    }

    pub fn height(&self) -> f64 {
        self.height / self.zoom()
    }

    pub fn resize(&mut self, width: f64, height: f64) -> bool {
        let reflow = width != self.width;
        self.width = width;
        self.height = height;
        reflow
    }

    pub fn adjust(&mut self, command: &str) -> bool {
        // Bound the layout width and keep the point transform invertible.
        let next = match command {
            "zoom-in" => (self.tenths + 1).min(30),
            "zoom-out" => (self.tenths - 1).max(5),
            _ => 10,
        };
        let reflow = self.tenths != next;
        self.tenths = next;
        reflow
    }

    pub fn point(&self, x: f64, y: f64, scroll: f64) -> Option<(f64, f64)> {
        // Clip in view points before adding the document scroll. Otherwise a
        // click in the toolbar could activate an offscreen link.
        if !(0.0..self.width).contains(&x) || !(0.0..self.height).contains(&y) {
            return None;
        }
        Some((x / self.zoom(), y / self.zoom() + scroll))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_bounds_and_resize_keep_the_view_transform_coherent() {
        let mut view = Viewport::default();
        for _ in 0..40 {
            view.adjust("zoom-in");
        }
        assert!(!view.adjust("zoom-in"));
        assert!(view.resize(1200., 600.));
        assert_eq!((view.width(), view.height()), (400., 200.));
        assert_eq!(view.point(300., 150., 2.), Some((100., 52.)));
        assert_eq!(view.point(1200., 0., 2.), None);
        for _ in 0..40 {
            view.adjust("zoom-out");
        }
        assert!(!view.adjust("zoom-out"));
        assert_eq!(view.width(), 2400.);
        assert!(!view.resize(1200., 700.));
        assert_eq!(view.height(), 1400.);
    }
}
