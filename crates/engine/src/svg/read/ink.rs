//! The paint of a shape: one color or a gradient of the document.
use super::*;

impl Reader<'_, '_> {
    pub(super) fn ink(
        &self,
        source: &Source,
        opacity: f64,
        map: Matrix,
        bounds: [f64; 4],
    ) -> Option<Ink> {
        let alpha = (opacity.clamp(0., 1.) * 255.).round() as u8;
        let solid = |color: u32| {
            let own = (color & 255) * u32::from(alpha) / 255;
            (own > 0).then_some(Ink::Solid(color & !255 | own))
        };
        match source {
            Source::None => None,
            Source::Color(color) => solid(*color),
            Source::Reference(name, fallback) => match self.gradient(name, map, bounds) {
                Some(gradient) => (alpha > 0).then(|| Ink::Gradient(Arc::new(gradient), alpha)),
                None => solid((*fallback)?),
            },
        }
    }

    pub(super) fn gradient(&self, name: &str, map: Matrix, bounds: [f64; 4]) -> Option<Gradient> {
        let mut id = *self.library.ids.get(name)?;
        let mut merged = Attributes::new();
        let mut stops = Vec::new();
        let mut kind = "";
        // Each gradient can borrow whatever it leaves out from another one.
        for _ in 0..8 {
            let (name, attributes, children) = self.library.element(id)?;
            if !matches!(name, "linearGradient" | "radialGradient") {
                return None;
            }
            if kind.is_empty() {
                kind = name;
            }
            for (key, value) in attributes {
                merged.entry(key.clone()).or_insert_with(|| value.clone());
            }
            if stops.is_empty() {
                stops = self.stops(children);
            }
            match self.target(attributes) {
                Some(next) => id = next,
                None => break,
            }
        }
        if stops.is_empty() {
            return None;
        }
        let boxed = merged.get("gradientUnits").map(String::as_str) != Some("userSpaceOnUse");
        let whole = if boxed { (1., 1.) } else { self.size };
        let get = |key: &str, whole: f64, default: f64| {
            let value = merged.get(key).and_then(|v| length(v, whole));
            value.unwrap_or(default * whole)
        };
        // The box is measured after the transform, so it needs none itself.
        let mut space = if boxed {
            let [x, y, w, h] = bounds;
            Matrix::translate(x, y).then_inner(Matrix::scale(w.max(1e-9), h.max(1e-9)))
        } else {
            map
        };
        if let Some(own) = merged.get("gradientTransform") {
            space = space.then_inner(Matrix::parse(own)?);
        }
        let radial = kind == "radialGradient";
        let unit = if radial {
            let r = get("r", whole.0, 0.5);
            Matrix::translate(get("cx", whole.0, 0.5), get("cy", whole.1, 0.5))
                .then_inner(Matrix::scale(r, r))
        } else {
            let (x1, y1) = (get("x1", whole.0, 0.), get("y1", whole.1, 0.));
            let (dx, dy) = (get("x2", whole.0, 1.) - x1, get("y2", whole.1, 0.) - y1);
            Matrix([dx, dy, -dy, dx, x1, y1])
        };
        Some(Gradient {
            map: space.then_inner(unit).inverse()?,
            radial,
            spread: match merged.get("spreadMethod").map(String::as_str) {
                Some("reflect") => Spread::Reflect,
                Some("repeat") => Spread::Repeat,
                _ => Spread::Pad,
            },
            stops,
        })
    }

    pub(super) fn stops(&self, children: &[NodeId]) -> Vec<(f64, u32)> {
        let mut last = 0_f64;
        let mut stops = Vec::new();
        for &child in children {
            let Some(("stop", attributes, _)) = self.library.element(child) else {
                continue;
            };
            let mut style = Style::new(Inherited::default());
            self.present((child, "stop"), attributes, &mut style);
            let at = attributes.get("offset").and_then(|v| length(v, 1.));
            // A stop never lies before the one written ahead of it.
            last = at.unwrap_or(0.).clamp(0., 1.).max(last);
            let (color, opacity) = style.stop;
            let alpha = (f64::from(color & 255) * opacity).round() as u32;
            stops.push((last, color & !255 | alpha));
        }
        stops
    }
}
