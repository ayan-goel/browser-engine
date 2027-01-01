//! What page rules say about vector drawings. The drawing reads its own
//! attributes, so a rule only has to arrive there in the same spelling.
use super::{
    Computed, Display, InlinePolicy,
    color::Color,
    declaration::{Choice, Specified},
    token::Token::{self, *},
};
use crate::html::{Document, NodeId, NodeKind};
use crate::map::HashMap;
use std::sync::Arc;

#[derive(Clone)]
enum Value {
    Paint(Color),
    Text(Arc<str>),
}

#[derive(Clone)]
pub(super) struct Property {
    name: &'static str,
    value: Choice<Value>,
}

pub(super) type Draft = Vec<Property>;

const PAINTS: [&str; 3] = ["fill", "stroke", "stop-color"];
const NUMBERS: [&str; 6] = [
    "fill-opacity",
    "stroke-opacity",
    "stop-opacity",
    "stroke-width",
    "stroke-dashoffset",
    "stroke-miterlimit",
];
const WORDS: [&str; 4] = [
    "stroke-linecap",
    "stroke-linejoin",
    "fill-rule",
    "clip-rule",
];

/// Inline styles with the attributes that only the cascade can read, since
/// the drawing knows no variables. Such an attribute should lose against a
/// rule, but a page that writes one has no rule for the same part.
pub(super) fn inline(
    doc: &Document,
    ids: &[NodeId],
    policy: InlinePolicy,
) -> HashMap<NodeId, String> {
    let mut found = HashMap::default();
    for &id in ids {
        let attributes = match doc.get(id).map(|node| &node.kind) {
            Some(NodeKind::Foreign { attributes, .. }) => attributes,
            Some(NodeKind::Element { name, attributes }) if name == "svg" => attributes,
            _ => continue,
        };
        let mut css = String::new();
        for name in PAINTS {
            if let Some(value) = attributes.get(name)
                && value.trim_ascii_start().starts_with("var(")
                && !value.contains([';', '{', '}'])
            {
                css += &format!("{name}:{value};");
            }
        }
        if !css.is_empty() {
            let style = attributes.get("style").filter(|_| !policy.block_attributes);
            css += style.map_or("", String::as_str);
            found.insert(id, css);
        }
    }
    found
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        let find = |list: &[&'static str]| list.iter().copied().find(|key| *key == name);
        let text = |text: String| Some(Value::Text(text.into()));
        let (name, value) = if let Some(name) = find(&PAINTS) {
            let value = Choice::parse(tokens, name != "stop-color", |v| match v {
                [Name(word)] if word.eq_ignore_ascii_case("none") => text("none".into()),
                [Function(name, body)] if name.eq_ignore_ascii_case("url") => {
                    // Kept on one line of a small list of declarations.
                    let safe = body.len() <= 256 && !body.contains([';', ':', '{']);
                    safe.then(|| text(format!("url({body})")))?
                }
                v => Color::parse(v).map(Value::Paint),
            })?;
            (name, value)
        } else if let Some(name) = find(&NUMBERS) {
            let value = Choice::parse(tokens, name != "stop-opacity", |v| match v {
                [Number(n, "%")] if name.ends_with("opacity") => text(format!("{}", n / 100.)),
                [Number(n, unit)] => text(format!("{n}{unit}")),
                _ => None,
            })?;
            (name, value)
        } else if let Some(name) = find(&WORDS) {
            let value = Choice::parse(tokens, true, |v| match v {
                [Name(word)] => text(word.to_ascii_lowercase()),
                _ => None,
            })?;
            (name, value)
        } else if name == "stroke-dasharray" {
            let value = Choice::parse(tokens, true, |v| {
                let mut out = String::new();
                for token in v {
                    match token {
                        Number(n, "" | "px") => out += &format!(" {n}"),
                        Space | Delim(',') => {}
                        Name(word) if word.eq_ignore_ascii_case("none") => {}
                        _ => return None,
                    }
                }
                text(out)
            })?;
            ("stroke-dasharray", value)
        } else {
            return None;
        };
        Some(Self { name, value })
    }

    pub fn apply(&self, style: &mut Specified) {
        let draft = style.visual.get_or_insert_with(Default::default);
        let list = draft.ink.get_or_insert_with(Default::default);
        list.retain(|other| other.name != self.name);
        list.push(self.clone());
    }
}

fn write(style: Option<&super::visual::Draft>, color: u32, em: f64, rem: f64, out: &mut String) {
    let list = style.and_then(|v| v.ink.as_ref());
    for Property { name, value } in list.into_iter().flat_map(|list| list.iter()) {
        let value = match value {
            Choice::Inherit => continue,
            Choice::Initial if *name == "stroke" => "none".into(),
            Choice::Initial if PAINTS.contains(name) => "#000".into(),
            Choice::Initial => match *name {
                "stroke-dashoffset" => "0".into(),
                "stroke-dasharray" => "none".into(),
                "stroke-miterlimit" => "4".into(),
                _ => "1".into(),
            },
            Choice::Value(Value::Text(text)) => text.to_string(),
            Choice::Value(Value::Paint(paint)) => {
                format!("#{:08x}", paint.clone().resolve(color, em, rem))
            }
        };
        *out += name;
        *out += ":";
        *out += &value;
        *out += ";";
    }
}

/// The declarations an element passes to the drawings inside it.
pub(super) fn resolve(
    style: Option<&super::visual::Draft>,
    parent: &Computed,
    output: &Computed,
    rem: f64,
) -> Option<Arc<str>> {
    let own = style.is_some_and(|v| v.ink.is_some());
    if !own {
        return parent.shared_ink();
    }
    let mut out = parent.ink().unwrap_or_default().to_owned();
    write(style, output.color, output.font.size, rem, &mut out);
    Some(out.into())
}

/// The declarations that rules give one part of a drawing.
pub(super) fn part(style: &Specified, outer: &Computed, rem: f64) -> Option<Arc<str>> {
    let em = outer.font.size;
    let mut out = String::new();
    let mut color = outer.color;
    if let Choice::Value(own) = &style.color {
        color = own.clone().resolve(color, em, rem);
        out = format!("color:#{color:08x};");
    }
    if matches!(style.display, Choice::Value(Display::None)) {
        out += "display:none;";
    }
    if let Some(extra) = style.visual.as_ref().and_then(|v| v.extra.as_ref()) {
        extra.drawn(&mut out);
    }
    write(style.visual.as_deref(), color, em, rem, &mut out);
    (!out.is_empty()).then(|| out.into())
}

impl Computed {
    /// Declarations for a drawing or one of its parts.
    pub fn ink(&self) -> Option<&str> {
        self.effects()?.ink.as_deref()
    }

    fn shared_ink(&self) -> Option<Arc<str>> {
        self.effects()?.ink.clone()
    }

    pub(super) fn set_ink(&mut self, ink: Option<Arc<str>>) {
        if ink.is_some() {
            let first = super::visual::Effects {
                ink: ink.clone(),
                ..Default::default()
            };
            self.extend(first).ink = ink;
        }
    }
}
