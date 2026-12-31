mod parse;
mod property;
use parse::any;
#[cfg(test)]
pub(super) use parse::declarations;
pub(super) use parse::{accepts, with_faces};
use property::{Property, property};

use super::{
    BoxSizing, Display, Float, OverflowWrap, Position, VerticalAlign,
    border::Border,
    color::Color,
    dimensions::Dimensions,
    list_style,
    token::{
        Token::{self, *},
        trim,
    },
    typography::{Faces, Text},
    variables::{self, Custom, Environment, Template},
};
use std::rc::Rc;

#[derive(Clone, Copy, Default)]
pub(super) enum Choice<T> {
    #[default]
    Initial,
    Inherit,
    Value(T),
}

impl<T> Choice<T> {
    pub(super) fn parse(
        tokens: &[Token<'_>],
        inherits: bool,
        parse: impl FnOnce(&[Token<'_>]) -> Option<T>,
    ) -> Option<Self> {
        match tokens {
            [Name(s)] if s.eq_ignore_ascii_case("inherit") => Some(Self::Inherit),
            [Name(s)] if s.eq_ignore_ascii_case("initial") => Some(Self::Initial),
            [Name(s)] if s.eq_ignore_ascii_case("unset") => Some(if inherits {
                Self::Inherit
            } else {
                Self::Initial
            }),
            _ => parse(tokens).map(Self::Value),
        }
    }

    pub(super) fn resolve<U>(self, initial: U, parent: U, compute: impl FnOnce(T) -> U) -> U {
        match self {
            Self::Initial => initial,
            Self::Inherit => parent,
            Self::Value(value) => compute(value),
        }
    }
}

pub(super) struct Specified {
    pub sizing: Choice<BoxSizing>,
    pub float: Choice<Float>,
    pub wrap: Choice<OverflowWrap>,
    pub vertical: Choice<VerticalAlign>,
    pub display: Choice<Display>,
    pub position: Choice<Position>,
    pub list: list_style::Draft,
    pub inline_size: Choice<bool>,
    pub text: Text,
    pub dimensions: Dimensions,
    pub border: Border,
    pub color: Choice<Color>,
    pub background: Choice<Color>,
    pub visual: Option<Box<super::visual::Draft>>,
    pub ua: super::ua::Base,
}

pub(super) fn defaults(
    name: &str,
    attributes: &std::collections::BTreeMap<String, String>,
    control: Option<crate::html::Control>,
    query_width: Option<f64>,
) -> Specified {
    let link = name == "a" && attributes.contains_key("href");
    use Choice::*;
    let display = match name {
        "html" | "body" | "div" | "main" | "section" | "header" | "footer" | "aside"
        | "article" | "nav" | "form" | "address" | "hr" | "p" | "pre" | "xmp" | "listing"
        | "plaintext" | "ol" | "ul" | "dir" | "menu" | "blockquote" | "h1" | "h2" | "h3" | "h4"
        | "h5" | "h6" => Display::Block,
        "li" => Display::ListItem,
        _ => Display::html(name),
    };
    let mut defaults = Specified {
        sizing: Initial,
        float: Initial,
        wrap: Inherit,
        vertical: Initial,
        ua: Default::default(),
        display: Value(display),
        position: Initial,
        list: Default::default(),
        inline_size: Initial,
        dimensions: Dimensions::defaults(name),
        border: Border::initial(),
        text: Text::defaults(name, link, query_width),
        color: if link {
            Value(Color::Rgba(0x0000eeff))
        } else {
            Inherit
        },
        background: Initial,
        visual: None,
    };
    if name == "img" {
        defaults.dimensions.hints(attributes);
    }
    if let Some(kind) = control {
        defaults.control(kind, attributes.contains_key("disabled"));
    }
    defaults
}

impl Specified {
    fn control(&mut self, kind: crate::html::Control, disabled: bool) {
        use crate::html::Control::*;
        // Set defaults before author matching so transparent backgrounds,
        // absent borders and disabled-state colors remain overridable.
        let ink = if disabled { 0x646e78ff } else { 0x000000ff };
        self.color = Choice::Value(Color::Rgba(ink));
        if kind == Hidden {
            return;
        }
        let button = matches!(kind, Submit | Button);
        self.text.control(button);
        self.ua.align = self.text.align;
        // Browsers draw two pixels of edge. One drawn pixel and one more of
        // padding look lighter and give every box the same size.
        let padding = match kind {
            Submit | Button => [2., 7.],
            Field | Password => [2., 3.],
            Select => [1., 4.],
            Area => [2., 2.],
            List => [0., 2.],
            _ => [0., 0.],
        };
        self.dimensions.cushion(padding);
        if kind == Area {
            self.text.area();
        }
        if !matches!(kind, Field | Password | Area) {
            self.ua.sizing = Choice::Value(BoxSizing::BorderBox);
            self.sizing = self.ua.sizing;
        }
        if button || matches!(kind, Select | List | Area) {
            self.display = Choice::Value(Display::InlineBlock);
        }
        if matches!(kind, Checkbox | Radio) {
            let (bottom, left) = if kind == Radio { (0., 5.) } else { (3., 4.) };
            self.dimensions.surround([3., 3., bottom, left]);
        }
        if kind == Radio {
            return;
        }
        self.border = Border::control(disabled);
        let paper = match kind {
            _ if disabled => 0xe6eaeeff,
            Submit | Button => 0xeff2f5ff,
            _ => 0xffffffff,
        };
        self.background = Choice::Value(Color::Rgba(paper));
    }
}

enum Value<'a> {
    Ready(Property),
    /// Shared with the environments of the elements that it applies to.
    Custom(Rc<Custom<'a>>),
    Pending(String, Template<'a>),
}

pub(super) struct Declaration<'a> {
    pub(super) important: bool,
    value: Value<'a>,
}

/// A property whose variables are in place, read like any other.
fn substituted(name: &str, parts: &[variables::Component<'_>], faces: &Faces) -> Option<Property> {
    let values = variables::tokens(parts)?;
    let values = trim(&values);
    let read = |name: &str, values: &[Token<'_>]| {
        super::simplify::simplify(values)
            .and_then(|parts| any(name, trim(&variables::tokens(&parts)?), faces))
            .or_else(|| any(name, values, faces))
    };
    read(name, values).or_else(|| {
        let (name, values) = super::spelling::canonical(name, values)?;
        read(&name, &values)
    })
}

impl<'a> Declaration<'a> {
    pub(super) fn custom(&self) -> Option<&Rc<Custom<'a>>> {
        match &self.value {
            Value::Custom(value) => Some(value),
            _ => None,
        }
    }

    /// Whether a generated box can come from this rule at all.
    pub(super) fn sets_content(&self) -> bool {
        match &self.value {
            Value::Ready(property) => {
                matches!(property, Property::Content(p) if p.is_content())
            }
            Value::Pending(name, _) => name == "content",
            Value::Custom(_) => false,
        }
    }

    pub(super) fn apply(
        &self,
        style: &mut Specified,
        env: &Environment<'a>,
        element: &str,
        faces: &Faces,
    ) {
        match &self.value {
            Value::Custom(_) => {}
            Value::Ready(property) => property.apply(style, element),
            Value::Pending(name, template) => {
                // An invalid computed value still won the cascade. Apply unset
                // at its own priority, including every border shorthand field.
                env.expand(template)
                    .and_then(|parts| substituted(name, &parts, faces))
                    .or_else(|| any(name, &[Name("unset")], faces))
                    .expect("pending properties were validated with unset")
                    .apply(style, element);
            }
        }
    }
}
