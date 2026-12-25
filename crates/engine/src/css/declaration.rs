mod parse;
mod property;
#[cfg(test)]
pub(super) use parse::declarations;
pub(super) use parse::with_faces;
use property::{Property, property};

use super::{
    BoxSizing, Display, Float, ListStyleType, OverflowWrap, Position, VerticalAlign,
    border::Border,
    color::Color,
    dimensions::Dimensions,
    token::{
        Token::{self, *},
        trim,
    },
    typography::Text,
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
        | "plaintext" | "ol" | "ul" | "li" | "blockquote" | "h1" | "h2" | "h3" | "h4" | "h5"
        | "h6" => Display::Block,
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
