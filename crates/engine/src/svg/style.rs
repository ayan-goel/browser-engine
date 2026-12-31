//! Presentation of one drawing: attributes, then its own small sheet, then
//! inline declarations. Each value is inherited except where noted.
use super::stroke::{Cap, Join, Line};
use super::{path::numbers, shapes::length};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Source {
    None,
    Color(u32),
    /// A gradient by name, and what to use if there is none.
    Reference(String, Option<u32>),
}

/// What the page around an inline drawing decides about it.
#[derive(Clone, Copy, Default)]
pub struct Inherited {
    /// The text color, which `currentColor` names.
    pub color: Option<u32>,
}

#[derive(Clone)]
pub(super) struct Style {
    pub color: u32,
    pub fill: Source,
    pub stroke: Source,
    pub fill_opacity: f64,
    pub stroke_opacity: f64,
    /// The product of every group around the shape.
    pub opacity: f64,
    pub line: Line,
    pub dash: Vec<f64>,
    pub dash_offset: f64,
    pub even_odd: bool,
    pub clip_even_odd: bool,
    pub hidden: bool,
    /// Not inherited. The element and all it holds are skipped.
    pub gone: bool,
    /// Not inherited. The outlines that cut this element.
    pub clip: Option<String>,
    pub stop: (u32, f64),
}

impl Style {
    pub fn new(inherited: Inherited) -> Self {
        let color = inherited.color.unwrap_or(0xff);
        Self {
            color,
            fill: Source::Color(0xff),
            stroke: Source::None,
            fill_opacity: 1.,
            stroke_opacity: 1.,
            opacity: 1.,
            line: Line {
                width: 1.,
                cap: Cap::Butt,
                join: Join::Miter,
                miter: 4.,
            },
            dash: Vec::new(),
            dash_offset: 0.,
            even_odd: false,
            clip_even_odd: false,
            hidden: false,
            gone: false,
            clip: None,
            stop: (0xff, 1.),
        }
    }

    pub fn child(&self) -> Self {
        Self {
            gone: false,
            clip: None,
            stop: (0xff, 1.),
            ..self.clone()
        }
    }

    fn paint(&self, text: &str) -> Option<Source> {
        let text = text.trim();
        if text.eq_ignore_ascii_case("none") {
            return Some(Source::None);
        }
        if let Some(rest) = text.strip_prefix("url(") {
            let (name, after) = rest.split_once(')')?;
            let name = name.trim().trim_matches(['"', '\'']);
            let fallback = crate::css::paint(after, self.color);
            return Some(Source::Reference(name.strip_prefix('#')?.into(), fallback));
        }
        crate::css::paint(text, self.color).map(Source::Color)
    }

    pub fn set(&mut self, name: &str, value: &str) {
        let value = value.trim();
        let value = value.strip_suffix("!important").unwrap_or(value).trim();
        if value.eq_ignore_ascii_case("inherit") {
            return;
        }
        let number = || length(value, 1.);
        let share = || number().map(|n| n.clamp(0., 1.));
        match name {
            "color" => {
                if let Some(color) = crate::css::paint(value, self.color) {
                    self.color = color;
                }
            }
            "fill" => self.fill = self.paint(value).unwrap_or(self.fill.clone()),
            "stroke" => self.stroke = self.paint(value).unwrap_or(self.stroke.clone()),
            "fill-opacity" => self.fill_opacity = share().unwrap_or(self.fill_opacity),
            "stroke-opacity" => self.stroke_opacity = share().unwrap_or(self.stroke_opacity),
            "opacity" => self.opacity *= share().unwrap_or(1.),
            "stroke-width" => {
                self.line.width = number().filter(|n| *n >= 0.).unwrap_or(self.line.width);
            }
            "stroke-linecap" => {
                self.line.cap = match value {
                    "round" => Cap::Round,
                    "square" => Cap::Square,
                    _ => Cap::Butt,
                };
            }
            "stroke-linejoin" => {
                self.line.join = match value {
                    "round" => Join::Round,
                    "bevel" => Join::Bevel,
                    _ => Join::Miter,
                };
            }
            "stroke-miterlimit" => self.line.miter = number().unwrap_or(self.line.miter),
            "stroke-dasharray" => self.dash = numbers(value).unwrap_or_default(),
            "stroke-dashoffset" => self.dash_offset = number().unwrap_or(0.),
            "fill-rule" => self.even_odd = value == "evenodd",
            "clip-rule" => self.clip_even_odd = value == "evenodd",
            "visibility" => self.hidden = value != "visible",
            "display" => self.gone = value == "none",
            "clip-path" => {
                let name = value.strip_prefix("url(").and_then(|v| v.split_once(')'));
                self.clip = name.and_then(|(name, _)| {
                    let name = name.trim().trim_matches(['"', '\'']);
                    name.strip_prefix('#').map(Into::into)
                });
            }
            "stop-color" => {
                if let Some(color) = crate::css::paint(value, self.color) {
                    self.stop.0 = color;
                }
            }
            "stop-opacity" => self.stop.1 = share().unwrap_or(1.),
            _ => {}
        }
    }

    pub fn declarations(&mut self, text: &str) {
        for part in text.split(';') {
            if let Some((name, value)) = part.split_once(':') {
                self.set(name.trim(), value);
            }
        }
    }
}

/// Rules of the drawing's own style element. Drawing programs write one
/// class per look, so only single names are read.
#[derive(Default)]
pub(super) struct Rules(Vec<(String, String)>);

impl Rules {
    pub fn add(&mut self, text: &str) {
        let mut rest = text;
        while let Some((head, tail)) = rest.split_once('{') {
            let (body, tail) = tail.split_once('}').unwrap_or((tail, ""));
            rest = tail;
            let head = head.rsplit("*/").next().unwrap_or(head);
            for selector in head.split(',').map(str::trim) {
                let name = selector.trim_start_matches(['.', '#']);
                let simple = !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_alphanumeric() || "-_".contains(c));
                if simple && self.0.len() < 4096 {
                    self.0.push((selector.into(), body.into()));
                }
            }
        }
    }

    pub fn apply(&self, name: &str, attributes: &BTreeMap<String, String>, style: &mut Style) {
        let classes = attributes.get("class").map_or("", String::as_str);
        let id = attributes.get("id").map_or("", String::as_str);
        // Names first, then classes, then the ID, each in source order.
        for kind in 0..3 {
            for (selector, body) in &self.0 {
                let hit = match (kind, selector.as_bytes()[0]) {
                    (1, b'.') => classes
                        .split_ascii_whitespace()
                        .any(|c| c == &selector[1..]),
                    (2, b'#') => !id.is_empty() && id == &selector[1..],
                    (0, b'.' | b'#') => false,
                    (0, _) => selector == name,
                    _ => false,
                };
                if hit {
                    style.declarations(body);
                }
            }
        }
    }
}
