//! Inert replacements for the supported static HTML controls.
use super::*;
use crate::font::MAX_SCALARS;
use crate::html::{Control, Node};

mod area;
mod choice;
mod marks;
use area::Area;
use choice::Choice;

// The grey that browsers use for a hint in an empty field.
const HINT: u32 = 0x757575ff;

#[derive(Clone, Copy)]
pub(super) enum Face<'a> {
    Field(&'a str, u16),
    /// The hint of an empty field.
    Hint(&'a str, u16),
    Password(usize, u16),
    Button(&'a str),
    Choice(Choice<'a>),
    Area(Area<'a>),
    Checkbox(bool),
    Radio(bool),
}

// Keep one excess scalar so the ordinary font limit still rejects a
// long run. Never allocate a token-sized string of replacement glyphs.
fn single_line(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars()
        .filter(|c| !matches!(c, '\r' | '\n'))
        .take(MAX_SCALARS + 1)
}

fn caption(text: &str) -> String {
    text.split_ascii_whitespace()
        .flat_map(|word| std::iter::once(' ').chain(word.chars()))
        .skip(1)
        .take(MAX_SCALARS + 1)
        .collect()
}

impl<'a> Face<'a> {
    pub fn read(doc: &'a Overlay<'a>, node: &'a Node) -> Option<Self> {
        let NodeKind::Element { name, attributes } = &node.kind else {
            return None;
        };
        let value = |fallback| attributes.get("value").map_or(fallback, String::as_str);
        let size = || {
            attributes
                .get("size")?
                .parse::<u16>()
                .ok()
                .filter(|n| (1..=256).contains(n))
        };
        let checked = || attributes.contains_key("checked");
        Some(match Control::read(name, attributes)? {
            Control::Hidden => return None,
            Control::Field => match (value(""), attributes.get("placeholder")) {
                ("", Some(hint)) => Self::Hint(hint, size().unwrap_or(20)),
                (text, _) => Self::Field(text, size().unwrap_or(20)),
            },
            // INVARIANT: No password bytes enter a span, measure callback,
            // painter cache or scene. Retain only the bounded scalar count.
            Control::Password => {
                Self::Password(single_line(value("")).count(), size().unwrap_or(20))
            }
            Control::Checkbox => Self::Checkbox(checked()),
            Control::Radio => Self::Radio(checked()),
            Control::Submit => Self::Button(value("Submit")),
            Control::Select | Control::List => Self::Choice(Choice { doc, select: node }),
            Control::Area => Self::Area(Area { doc, node }),
            Control::Button if name == "input" => {
                let reset = attributes
                    .get("type")
                    .is_some_and(|t| t.eq_ignore_ascii_case("reset"));
                Self::Button(value(if reset { "Reset" } else { "" }))
            }
            // Preserve normal traversal for rich labels. Flattening arbitrary
            // descendants could expose hidden text or discard their links.
            Control::Button => match node.children.as_slice() {
                [] => Self::Button(""),
                [id] => {
                    let NodeKind::Text(text) = &doc.get(*id)?.kind else {
                        return None;
                    };
                    Self::Button(text)
                }
                _ => return None,
            },
        })
    }

    pub fn intrinsic(self, style: &Computed, measure: Measure<'_>) -> (f64, f64) {
        let width = match self {
            Self::Choice(choice) => return choice.intrinsic(style, measure),
            Self::Area(area) => return area.intrinsic(style, measure),
            Self::Field(_, size) | Self::Hint(_, size) | Self::Password(_, size) => {
                f64::from(size) * measure("0", style.font)
            }
            Self::Button(text) => style.text_width(&caption(text), measure),
            Self::Checkbox(_) => return (11., 11.),
            Self::Radio(_) => return (13., 13.),
        };
        (width, style.line_height.max(style.font.size))
    }

    /// Distance from the baseline of the label to the end of the content.
    /// Nothing where the lower border stands on the baseline instead.
    pub fn descent(self, style: &Computed, height: f64) -> Option<f64> {
        let boxed = match self {
            Self::Checkbox(_) | Self::Radio(_) | Self::Area(_) => true,
            Self::Choice(choice) => choice.rows() > 0,
            _ => false,
        };
        let (ascent, descent) = style.font.extents();
        (!boxed).then_some((height - (ascent - descent)) / 2.)
    }

    pub fn size(self, style: &Computed, flow: &Flow<'_>, phase: Phase) -> (f64, f64) {
        let (width, height) = flow.block.dimensions(style, phase);
        let natural = self.intrinsic(style, flow.measure);
        let used = (width.unwrap_or(natural.0), height.unwrap_or(natural.1));
        phase.fit(style, &flow.block, used)
    }

    pub fn paint(self, flow: &mut Flow<'_>, bounds: Rect, edge: InlineBox<'_>) {
        if edge.style.hidden() || bounds.width <= 0. || bounds.height <= 0. {
            return;
        }
        let text = match self {
            Self::Field(text, _) | Self::Hint(text, _) => single_line(text).collect(),
            Self::Choice(choice) => return choice.paint(flow, bounds, edge),
            Self::Area(area) => return area.paint(flow, bounds, edge),
            Self::Password(n, _) => "•".repeat(n),
            Self::Button(text) => caption(text),
            Self::Checkbox(checked) => return marks::checkbox(flow, bounds, edge, checked),
            Self::Radio(checked) => return marks::radio(flow, bounds, edge, checked),
        };
        if text.is_empty() {
            return;
        }
        let style = edge.style;
        let width = style.text_width(&text, flow.measure);
        // Slanted ink may reach into the padding but never the frame. Clip
        // both painting and hits, even when the full advance exceeds the box.
        let (left, right) = edge.gutter();
        let clip = Rect {
            x: bounds.x - left.min(2.),
            width: bounds.width + left.min(2.) + right.min(2.),
            ..bounds
        };
        let spare = (bounds.width - width).max(0.);
        use crate::css::TextAlign::*;
        let offset = match style.text_align() {
            Right | End => spare,
            Center => spare / 2.,
            _ => 0.,
        };
        let run = Run {
            text,
            x: bounds.x + offset,
            y: bounds.y + (bounds.height - style.line_height) / 2.,
            width,
            height: style.line_height,
            font: style.font,
            link: edge.link,
            effect: style.owned_effect(),
        };
        flow.scene.items.push(Item {
            bounds: run.bounds(),
            clip: Some(clip),
            link: edge.link,
            paint: Paint::Text {
                run: flow.scene.runs.len(),
                color: Some(if matches!(self, Self::Hint(..)) {
                    HINT
                } else {
                    style.color
                }),
                underline: style.underline,
            },
        });
        flow.scene.runs.push(run);
    }
}
