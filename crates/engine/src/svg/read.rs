//! From elements to outlines.
mod ink;
mod library;
use super::{
    Clip, Contours, Drawing, Fit, Gradient, Inherited, Ink, MAX_DEPTH, MAX_NODES, MAX_POINTS,
    Matrix, Point, Shape,
    gradient::Spread,
    path::{Pen, numbers},
    shapes::{self, length},
    stroke,
    style::{Rules, Source, Style},
};
use crate::html::{Document, NodeId, NodeKind};
use crate::map::HashMap;
pub use library::Library;
use library::{fit, view};
use std::{collections::BTreeMap, sync::Arc};

type Attributes = BTreeMap<String, String>;

struct Reader<'l, 'd> {
    library: &'l Library<'d>,
    css: &'l dyn Fn(NodeId) -> Option<&'d str>,
    rules: Rules,
    /// What percentages refer to.
    size: (f64, f64),
    tolerance: f64,
    shapes: Vec<Shape>,
    points: usize,
    nodes: usize,
}

type Cut = Option<Arc<Clip>>;

impl Reader<'_, '_> {
    fn present(&self, (id, name): (NodeId, &str), attributes: &Attributes, style: &mut Style) {
        // Later values can refer to the color, so it comes first.
        if let Some(color) = attributes.get("color") {
            style.set("color", color);
        }
        for (key, value) in attributes {
            if key != "color" {
                style.set(key, value);
            }
        }
        self.rules.apply(name, attributes, style);
        if let Some(css) = (self.css)(id) {
            style.declarations(css);
        }
        if let Some(inline) = attributes.get("style") {
            style.declarations(inline);
        }
    }

    fn children(&mut self, id: NodeId, map: Matrix, style: &Style, cut: Cut, depth: usize) {
        let Some((_, _, children)) = self.library.element(id) else {
            return;
        };
        for &child in children {
            self.visit(child, map, style, cut.clone(), depth + 1);
        }
    }

    fn visit(&mut self, id: NodeId, map: Matrix, outer: &Style, cut: Cut, depth: usize) {
        let Some((name, attributes, _)) = self.library.element(id) else {
            return;
        };
        if depth > MAX_DEPTH || self.nodes == 0 {
            return;
        }
        self.nodes -= 1;
        // Definitions draw only where something refers to them.
        if matches!(
            name,
            "defs"
                | "symbol"
                | "clipPath"
                | "mask"
                | "pattern"
                | "marker"
                | "linearGradient"
                | "radialGradient"
                | "style"
                | "title"
                | "desc"
                | "metadata"
                | "text"
                | "image"
                | "foreignObject"
                | "filter"
                | "script"
        ) {
            return;
        }
        let mut style = outer.child();
        self.present((id, name), attributes, &mut style);
        if style.gone {
            return;
        }
        let map = match attributes.get("transform").map(|t| Matrix::parse(t)) {
            Some(Some(own)) => map.then_inner(own),
            // A broken transform would put the shape in the wrong place.
            Some(None) => return,
            None => map,
        };
        let cut = match &style.clip {
            Some(name) => self.clip(&name.clone(), map, cut, depth),
            None => cut,
        };
        match name {
            "g" | "a" | "switch" => self.children(id, map, &style, cut, depth),
            "svg" => {
                let map = map.then_inner(self.nested(attributes));
                self.children(id, map, &style, cut, depth);
            }
            "use" => self.reuse(attributes, map, &style, cut, depth),
            _ => self.shape(name, attributes, map, &style, cut),
        }
    }

    fn nested(&self, attributes: &Attributes) -> Matrix {
        let side = |key: &str, whole: f64| attributes.get(key).and_then(|v| length(v, whole));
        let (x, y) = (
            side("x", self.size.0).unwrap_or(0.),
            side("y", self.size.1).unwrap_or(0.),
        );
        let placed = Matrix::translate(x, y);
        let Some([left, top, w, h]) = view(attributes) else {
            return placed;
        };
        let inner = Drawing {
            width: None,
            height: None,
            view: Some([left, top, w, h]),
            fit: fit(attributes),
            shapes: Vec::new(),
        };
        let width = side("width", self.size.0).unwrap_or(self.size.0);
        let height = side("height", self.size.1).unwrap_or(self.size.1);
        placed.then_inner(inner.place(width, height))
    }

    fn target(&self, attributes: &Attributes) -> Option<NodeId> {
        let link = attributes
            .get("href")
            .or_else(|| attributes.get("xlink:href"))?;
        self.library.ids.get(link.strip_prefix('#')?).copied()
    }

    fn reuse(
        &mut self,
        attributes: &Attributes,
        map: Matrix,
        style: &Style,
        cut: Cut,
        depth: usize,
    ) {
        let Some(id) = self.target(attributes) else {
            return;
        };
        let Some((name, own, _)) = self.library.element(id) else {
            return;
        };
        if name != "symbol" && name != "svg" {
            let side = |key: &str| attributes.get(key).and_then(|v| length(v, 0.));
            let (x, y) = (side("x").unwrap_or(0.), side("y").unwrap_or(0.));
            let map = map.then_inner(Matrix::translate(x, y));
            return self.visit(id, map, style, cut, depth + 1);
        }
        // The place and size come from the use, the view from the symbol.
        let mut merged = own.clone();
        for key in ["x", "y", "width", "height"] {
            merged.remove(key);
            if let Some(value) = attributes.get(key) {
                merged.insert(key.into(), value.clone());
            }
        }
        let map = map.then_inner(self.nested(&merged));
        let mut inner = style.child();
        self.present((id, name), own, &mut inner);
        self.children(id, map, &inner, cut, depth + 1);
    }

    fn outline(&mut self, name: &str, attributes: &Attributes, map: Matrix) -> Option<Pen> {
        let mut pen = Pen::new(map, self.tolerance, self.points);
        shapes::draw(name, attributes, self.size, &mut pen).then_some(pen)
    }

    fn clip(&mut self, name: &str, map: Matrix, outer: Cut, depth: usize) -> Cut {
        let Some(&id) = self.library.ids.get(name) else {
            return outer;
        };
        let Some((_, attributes, children)) = self.library.element(id) else {
            return outer;
        };
        let units = attributes.get("clipPathUnits").map(String::as_str);
        // The bounding box is not known here. Drawing too much beats
        // cutting the wrong part away.
        if units == Some("objectBoundingBox") || depth > MAX_DEPTH {
            return outer;
        }
        let mut contours = Contours::new();
        let mut even_odd = false;
        for &child in children {
            let mut at = child;
            let mut map = map;
            if let Some(("use", attributes, _)) = self.library.element(child) {
                let own = attributes.get("transform").and_then(|t| Matrix::parse(t));
                map = map.then_inner(own.unwrap_or(Matrix::ONE));
                at = self.target(attributes).unwrap_or(child);
            }
            let Some((name, attributes, _)) = self.library.element(at) else {
                continue;
            };
            let own = attributes.get("transform").and_then(|t| Matrix::parse(t));
            let map = map.then_inner(own.unwrap_or(Matrix::ONE));
            let mut style = Style::new(Inherited::default());
            self.present((at, name), attributes, &mut style);
            even_odd |= style.clip_even_odd;
            if let Some(pen) = self.outline(name, attributes, map) {
                contours.extend(pen.done);
            }
        }
        Some(Arc::new(Clip {
            contours,
            even_odd,
            outer,
        }))
    }

    fn shape(&mut self, name: &str, attributes: &Attributes, map: Matrix, style: &Style, cut: Cut) {
        if style.hidden {
            return;
        }
        let Some(pen) = self.outline(name, attributes, map) else {
            return;
        };
        self.points -= pen
            .done
            .iter()
            .map(Vec::len)
            .sum::<usize>()
            .min(self.points);
        let bounds = bounds(&pen.done);
        if name != "line"
            && let Some(ink) =
                self.ink(&style.fill, style.opacity * style.fill_opacity, map, bounds)
        {
            self.shapes.push(Shape {
                contours: pen.done.clone(),
                even_odd: style.even_odd,
                ink,
                clip: cut.clone(),
            });
        }
        let grown = map.growth();
        let width = style.line.width * grown;
        if width > 0.
            && let Some(ink) = self.ink(
                &style.stroke,
                style.opacity * style.stroke_opacity,
                map,
                bounds,
            )
        {
            let mut closed = pen.closed;
            let dash: Vec<f64> = style.dash.iter().map(|n| n * grown).collect();
            let lines = stroke::dashed(pen.done, &mut closed, &dash, style.dash_offset * grown);
            let line = stroke::Line {
                width,
                ..style.line
            };
            let contours = stroke::outline(&lines, &closed, line);
            self.points -= contours
                .iter()
                .map(Vec::len)
                .sum::<usize>()
                .min(self.points);
            self.shapes.push(Shape {
                contours,
                even_odd: false,
                ink,
                clip: cut,
            });
        }
    }
}

fn bounds(contours: &Contours) -> [f64; 4] {
    let points = || contours.iter().flatten();
    let (mut low, mut high): (Point, Point) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for &(x, y) in points() {
        low = (low.0.min(x), low.1.min(y));
        high = (high.0.max(x), high.1.max(y));
    }
    if points().next().is_none() {
        return [0.; 4];
    }
    [low.0, low.1, high.0 - low.0, high.1 - low.1]
}
