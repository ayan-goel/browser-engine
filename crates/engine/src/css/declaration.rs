use super::{
    BoxSizing, Display, Float, ListStyleType, OverflowWrap, Position,
    border::{Border, BorderProperty},
    color::Color,
    dimensions::{DimensionProperty, Dimensions},
    token::{
        Token::{self, *},
        tokenize, trim,
    },
    typography::{Text, TextProperty},
    variables::{self, Custom, Environment, Template},
};

#[derive(Clone, Copy)]
pub(super) enum Choice<T> {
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
    pub display: Choice<Display>,
    pub position: Choice<Position>,
    pub list_style_type: Choice<ListStyleType>,
    pub inline_size: Choice<bool>,
    pub text: Text,
    pub dimensions: Dimensions,
    pub border: Border,
    pub color: Choice<Color>,
    pub background: Choice<Color>,
}

pub(super) fn defaults(name: &str, link: bool, query_width: Option<f64>) -> Specified {
    use Choice::*;
    let display = match name {
        "html" | "body" | "div" | "main" | "section" | "header" | "footer" | "aside"
        | "article" | "nav" | "form" | "address" | "hr" | "p" | "pre" | "ol" | "ul" | "li"
        | "blockquote" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => Display::Block,
        _ => Display::Inline,
    };
    Specified {
        sizing: Initial,
        float: Initial,
        wrap: Inherit,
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
    }
}

enum Property {
    Dimension(DimensionProperty),
    Border(BorderProperty),
    Text(TextProperty),
    Sizing(Choice<BoxSizing>),
    Float(Choice<Float>),
    Wrap(Choice<OverflowWrap>),
    Display(Choice<Display>),
    Position(Choice<Position>),
    ListStyleType(Choice<ListStyleType>),
    InlineSize(Choice<bool>),
    Color(Choice<Color>),
    Background(Choice<Color>),
}

fn property(name: &str, values: &[Token<'_>]) -> Option<Property> {
    Some(match name {
        "container-type" => Property::InlineSize(Choice::parse(values, false, |v| match v {
            [Name(s)] if s.eq_ignore_ascii_case("inline-size") => Some(true),
            [Name(s)] if s.eq_ignore_ascii_case("normal") => Some(false),
            _ => None,
        })?),
        "box-sizing" => Property::Sizing(BoxSizing::parse(values)?),
        "position" => Property::Position(Position::parse(values)?),
        "overflow-wrap" | "word-wrap" => Property::Wrap(OverflowWrap::parse(values)?),
        "float" => Property::Float(Float::parse(values)?),
        "display" => Property::Display(Choice::parse(values, false, Display::parse)?),
        "list-style-type" => {
            Property::ListStyleType(Choice::parse(values, true, ListStyleType::parse)?)
        }
        "color" => Property::Color(Choice::parse(values, true, Color::parse)?),
        "background" | "background-color" => {
            Property::Background(Choice::parse(values, false, Color::parse)?)
        }
        s if s.starts_with("border") => Property::Border(BorderProperty::parse(name, values)?),
        s if s.starts_with("margin")
            || s.starts_with("padding")
            || matches!(s, "width" | "height") =>
        {
            Property::Dimension(DimensionProperty::parse(name, values)?)
        }
        _ => Property::Text(TextProperty::parse(name, values)?),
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
                    .expect("deferred color properties support unset")
                    .apply(style, element);
            }
        }
    }
}

impl Property {
    fn apply(&self, style: &mut Specified, element: &str) {
        match *self {
            Property::Dimension(ref value) => value.apply(&mut style.dimensions),
            Property::Border(ref value) => value.apply(&mut style.border),
            Property::Text(ref value) => value.apply(&mut style.text, element),
            Property::InlineSize(value) => style.inline_size = value,
            Property::Position(value) => style.position = value,
            Property::Sizing(value) => style.sizing = value,
            Property::Wrap(value) => style.wrap = value,
            Property::Float(value) => style.float = value,
            Property::Display(value) => style.display = value,
            Property::ListStyleType(value) => style.list_style_type = value,
            Property::Color(ref value) => style.color = value.clone(),
            Property::Background(ref value) => style.background = value.clone(),
        }
    }
}

pub(super) fn declarations(css: &str) -> Vec<Declaration<'_>> {
    tokenize(css)
        .split(|t| *t == Delim(';'))
        .filter_map(|part| {
            let mut part = trim(part);
            // Nested at-rules end at their block even without a semicolon.
            while matches!(part.first(), Some(Delim('@'))) {
                let end = part.iter().position(|t| matches!(t, Block(_)))?;
                part = trim(&part[end + 1..]);
            }
            let [Name(name) | EscapedName(name), tail @ ..] = part else {
                return None;
            };
            let [Delim(':'), tail @ ..] = trim(tail) else {
                return None;
            };
            let mut values = trim(tail);
            let mut important = false;
            if let [before @ .., Name(word)] = values
                && word.eq_ignore_ascii_case("important")
                && let [rest @ .., Delim('!')] = trim(before)
            {
                values = trim(rest);
                important = true;
            }
            let value = if name.starts_with("--") || name.contains('\\') {
                Value::Custom(Custom::parse(name, values)?)
            } else {
                let key = name.to_ascii_lowercase();
                if let Some(parsed) = property(&key, values) {
                    Value::Ready(parsed)
                } else if matches!(
                    key.as_str(),
                    "color" | "background" | "background-color" | "border" | "border-color"
                ) {
                    let template = Template::parse(values)?;
                    if !template.has_variables() {
                        return None;
                    }
                    Value::Pending(key, template)
                } else {
                    return None;
                }
            };
            Some(Declaration { important, value })
        })
        .collect()
}
