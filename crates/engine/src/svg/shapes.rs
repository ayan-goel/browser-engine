//! The basic shapes as paths.
use super::path::{Pen, numbers};
use std::collections::BTreeMap;

type Attributes = BTreeMap<String, String>;

/// A length in the drawing's units. Percentages need the size they refer to.
pub(super) fn length(text: &str, whole: f64) -> Option<f64> {
    let text = text.trim();
    let end = text
        .find(|c: char| c.is_ascii_alphabetic() && !matches!(c, 'e' | 'E') || c == '%')
        .unwrap_or(text.len());
    // An exponent is part of the number, but `em` is a unit.
    let (number, unit) = match text.find("em") {
        Some(at) => text.split_at(at),
        None => text.split_at(end),
    };
    let n = number
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())?;
    Some(match unit.trim() {
        "" | "px" => n,
        "%" => n / 100. * whole,
        "em" | "rem" => n * 16.,
        "pt" => n * 4. / 3.,
        "pc" => n * 16.,
        "in" => n * 96.,
        "cm" => n * 96. / 2.54,
        "mm" => n * 96. / 25.4,
        _ => return None,
    })
}

/// Draw the element's outline. False means it is not a shape at all.
pub(super) fn draw(name: &str, attributes: &Attributes, (w, h): (f64, f64), pen: &mut Pen) -> bool {
    let get = |key: &str, whole: f64| attributes.get(key).and_then(|v| length(v, whole));
    let x = |key| get(key, w).unwrap_or(0.);
    let y = |key| get(key, h).unwrap_or(0.);
    // Percentages of a radius refer to the size of the diagonal.
    let round = (w.hypot(h)) / std::f64::consts::SQRT_2;
    match name {
        "path" => pen.data(attributes.get("d").map_or("", String::as_str)),
        "rect" => {
            let (left, top, width, height) = (x("x"), y("y"), x("width"), y("height"));
            if width <= 0. || height <= 0. {
                return true;
            }
            let (rx, ry) = (get("rx", w), get("ry", h));
            let rx = rx.or(ry).unwrap_or(0.).clamp(0., width / 2.);
            let ry = ry.or(Some(rx)).unwrap_or(0.).clamp(0., height / 2.);
            let (right, bottom) = (left + width, top + height);
            if rx <= 0. || ry <= 0. {
                pen.move_to((left, top));
                for point in [(right, top), (right, bottom), (left, bottom)] {
                    pen.line_to(point);
                }
                pen.close();
                return true;
            }
            let corner = |pen: &mut Pen, end| pen.arc((rx, ry), 0., (false, true), end);
            pen.move_to((left + rx, top));
            pen.line_to((right - rx, top));
            corner(pen, (right, top + ry));
            pen.line_to((right, bottom - ry));
            corner(pen, (right - rx, bottom));
            pen.line_to((left + rx, bottom));
            corner(pen, (left, bottom - ry));
            pen.line_to((left, top + ry));
            corner(pen, (left + rx, top));
            pen.close();
        }
        "circle" | "ellipse" => {
            let (cx, cy) = (x("cx"), y("cy"));
            let (rx, ry) = if name == "circle" {
                let r = get("r", round).unwrap_or(0.);
                (r, r)
            } else {
                (x("rx"), y("ry"))
            };
            if rx <= 0. || ry <= 0. {
                return true;
            }
            pen.move_to((cx + rx, cy));
            pen.arc((rx, ry), 0., (false, true), (cx - rx, cy));
            pen.arc((rx, ry), 0., (false, true), (cx + rx, cy));
            pen.close();
        }
        "line" => {
            pen.move_to((x("x1"), y("y1")));
            pen.line_to((x("x2"), y("y2")));
            pen.finish(false);
        }
        "polyline" | "polygon" => {
            let points = attributes.get("points").and_then(|v| numbers(v));
            for (i, pair) in points.unwrap_or_default().chunks_exact(2).enumerate() {
                if i == 0 {
                    pen.move_to((pair[0], pair[1]));
                } else {
                    pen.line_to((pair[0], pair[1]));
                }
            }
            if name == "polygon" {
                pen.close();
            } else {
                pen.finish(false);
            }
        }
        _ => return false,
    }
    true
}
