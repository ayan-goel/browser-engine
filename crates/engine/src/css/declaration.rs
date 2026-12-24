mod parse;
#[cfg(test)]
pub(super) use parse::declarations;
pub(super) use parse::with_faces;

use super::{
    BoxSizing, Display, Float, ListStyleType, OverflowWrap, Position, VerticalAlign,
    border::{Border, BorderProperty},
    color::Color,
    dimensions::{DimensionProperty, Dimensions},
    token::{
        Token::{self, *},
        trim,
    },
    typography::{Text, TextProperty},
    variables::{self, Custom, Environment, Template},
};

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
    pub list_style_type: Choice<ListStyleType>,
    pub inline_size: Choice<bool>,
    pub text: Text,
    pub dimensions: Dimensions,
    pub border: Border,
    pub color: Choice<Color>,
    pub background: Choice<Color>,
    pub visual: Option<Box<super::visual::Draft>>,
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
        | "article" | "nav" | "form" | "address" | "hr" | "p" | "pre" | "ol" | "ul" | "li"
        | "blockquote" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => Display::Block,
        _ => Display::Inline,
    };
    let mut defaults = Specified {
        sizing: Initial,
        float: Initial,
        wrap: Inherit,
        vertical: VerticalAlign::UNDECLARED,
        display: Value(display),
        position: Initial,
        list_style_type: match name {
            "ol" => Value(ListStyleType::Decimal),
            "ul" => Value(ListStyleType::Disc),
            _ => Inherit,
        },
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
        if disabled {
            self.color = Choice::Value(Color::Rgba(0x646e78ff));
        }
        if matches!(kind, Radio | Hidden) {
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

enum Property {
    Dimension(DimensionProperty),
    Border(BorderProperty),
    Radius(Choice<super::radius::Radius>),
    Text(TextProperty),
    Sizing(Choice<BoxSizing>),
    Float(Choice<Float>),
    Wrap(Choice<OverflowWrap>),
    Spacing(super::text_spacing::Property),
    Table(super::table::Property),
    Overflow(Choice<super::Overflow>),
    Display(Choice<Display>),
    Position(Choice<Position>),
    Sticky(super::sticky::Property),
    Limit(super::limits::Property),
    ListStyleType(Choice<ListStyleType>),
    InlineSize(Choice<bool>),
    Color(Choice<Color>),
    Transform(Choice<super::Transform>),
    Background(super::gradient::Background),
}

fn property(name: &str, values: &[Token<'_>]) -> Option<Property> {
    Some(match name {
        "container-type" => Property::InlineSize(Choice::parse(values, false, |v| match v {
            [Name(s)] if s.eq_ignore_ascii_case("inline-size") => Some(true),
            [Name(s)] if s.eq_ignore_ascii_case("normal") => Some(false),
            _ => None,
        })?),
        "transform" => Property::Transform(super::Transform::parse(values)?),
        "box-sizing" => Property::Sizing(BoxSizing::parse(values)?),
        "top" | "z-index" => Property::Sticky(super::sticky::Property::parse(name, values)?),
        "min-width" | "max-width" | "min-height" | "max-height" => {
            Property::Limit(super::limits::Property::parse(name, values)?)
        }
        "position" => Property::Position(Position::parse(values)?),
        "overflow" => Property::Overflow(super::Overflow::parse(values)?),
        "overflow-wrap" | "word-wrap" => Property::Wrap(OverflowWrap::parse(values)?),
        "letter-spacing" | "word-spacing" | "text-transform" | "text-indent" => {
            Property::Spacing(super::text_spacing::Property::parse(name, values)?)
        }
        "vertical-align" | "border-spacing" | "border-collapse" => {
            Property::Table(super::table::Property::parse(name, values)?)
        }
        "float" => Property::Float(Float::parse(values)?),
        "display" => Property::Display(Choice::parse(values, false, Display::parse)?),
        "list-style-type" => {
            Property::ListStyleType(Choice::parse(values, true, ListStyleType::parse)?)
        }
        "color" => Property::Color(Choice::parse(values, true, Color::parse)?),
        "background" | "background-color" | "background-image" => {
            Property::Background(super::gradient::Background::parse(name, values)?)
        }
        "border-radius" => Property::Radius(super::radius::Radius::parse(values)?),
        s if s.starts_with("border") => Property::Border(BorderProperty::parse(name, values)?),
        s if s.starts_with("margin")
            || s.starts_with("padding")
            || matches!(s, "width" | "height") =>
        {
            Property::Dimension(DimensionProperty::parse(name, values)?)
        }
        _ => return None,
    })
}

enum Value<'a> {
    Ready(Property),
    Custom(Custom<'a>),
    Pending(String, Template<'a>),
}

pub(super) struct Declaration<'a> {
    pub(super) important: bool,
    value: Value<'a>,
}

impl<'a> Declaration<'a> {
    pub(super) fn custom(&self) -> Option<&Custom<'a>> {
        match &self.value {
            Value::Custom(value) => Some(value),
            _ => None,
        }
    }

    pub(super) fn apply(&self, style: &mut Specified, env: &Environment<'a>, element: &str) {
        match &self.value {
            Value::Custom(_) => {}
            Value::Ready(property) => property.apply(style, element),
            Value::Pending(name, template) => {
                // An invalid computed value still won the cascade. Apply unset
                // at its own priority, including every border shorthand field.
                env.expand(template)
                    .and_then(|parts| property(name, trim(&variables::tokens(&parts)?)))
                    .or_else(|| property(name, &[Name("unset")]))
                    .expect("pending properties were validated with unset")
                    .apply(style, element);
            }
        }
    }
}

impl Property {
    fn apply(&self, style: &mut Specified, element: &str) {
        match *self {
            Property::Dimension(ref value) => value.apply(&mut style.dimensions),
            Property::Radius(v) => style.visual.get_or_insert_with(Default::default).radius = v,
            Property::Border(ref value) => value.apply(&mut style.border),
            Property::Text(ref value) => value.apply(&mut style.text, element),
            Property::InlineSize(value) => style.inline_size = value,
            Property::Sticky(value) => value.apply(style),
            Property::Limit(value) => value.apply(style),
            Property::Position(value) => style.position = value,
            Property::Sizing(value) => style.sizing = value,
            Property::Overflow(value) => value.apply(style),
            Property::Wrap(value) => style.wrap = value,
            Property::Spacing(value) => value.apply(style),
            Property::Table(value) => value.apply(style),
            Property::Float(value) => style.float = value,
            Property::Display(value) => style.display = value,
            Property::ListStyleType(value) => style.list_style_type = value,
            Property::Color(ref value) => style.color = value.clone(),
            Property::Transform(value) => value.apply(style),
            Property::Background(ref value) => value.apply(style),
        }
    }
}
