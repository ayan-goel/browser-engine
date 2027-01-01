//! Route each property name to the module that owns its grammar, then
//! store the winning value in the matching cascade slot.
use super::{Choice, Specified};
use crate::css::{
    BoxSizing, Display, Float, Overflow, OverflowWrap, Position, Transform, backdrop,
    border::BorderProperty,
    color::Color,
    decoration,
    dimensions::DimensionProperty,
    extra, flex, generated, grid, ink, limits, list_style, radius, sticky, table, text_spacing,
    token::Token::{self, *},
    typography::TextProperty,
    ua,
};

pub(super) enum Property {
    Dimension(DimensionProperty),
    Border(BorderProperty),
    Radius(Choice<radius::Radius>),
    Text(TextProperty),
    Sizing(Choice<BoxSizing>),
    Float(Choice<Float>),
    Wrap(Choice<OverflowWrap>),
    Spacing(text_spacing::Property),
    Table(table::Property),
    Overflow(Choice<Overflow>),
    Display(Choice<Display>),
    Position(Choice<Position>),
    Sticky(sticky::Property),
    Limit(limits::Property),
    Flex(flex::Property),
    Grid(grid::Property),
    Extra(extra::Property),
    Content(generated::Property),
    List(list_style::Property),
    Decoration(decoration::Property),
    InlineSize(Choice<bool>),
    Color(Choice<Color>),
    Transform(Choice<Transform>),
    Background(backdrop::Property),
    Ink(ink::Property),
    Revert(ua::Revert),
}

pub(super) fn property(name: &str, values: &[Token<'_>]) -> Option<Property> {
    // Horizontal LTR fixes both axes. Use the physical parser now so
    // declaration order and variable fallback share one winning slot.
    let name = match name {
        "inline-size" => "width",
        "block-size" => "height",
        "min-inline-size" => "min-width",
        "min-block-size" => "min-height",
        "max-inline-size" => "max-width",
        "max-block-size" => "max-height",
        name => name,
    };
    if let Some(value) = ua::Revert::parse(name, values) {
        return Some(Property::Revert(value));
    }
    Some(match name {
        "container-type" => Property::InlineSize(Choice::parse(values, false, |v| match v {
            [Name(s)] if s.eq_ignore_ascii_case("inline-size") => Some(true),
            [Name(s)] if s.eq_ignore_ascii_case("normal") => Some(false),
            _ => None,
        })?),
        "transform" => Property::Transform(Transform::parse(values)?),
        "box-sizing" => Property::Sizing(BoxSizing::parse(values)?),
        "top" | "right" | "bottom" | "left" | "inset" | "z-index" => {
            Property::Sticky(sticky::Property::parse(name, values)?)
        }
        key if key.starts_with("inset-") => Property::Sticky(sticky::Property::parse(key, values)?),
        "min-width" | "max-width" | "min-height" | "max-height" => {
            Property::Limit(limits::Property::parse(name, values)?)
        }
        "position" => Property::Position(Position::parse(values)?),
        "overflow" => Property::Overflow(Overflow::parse(values)?),
        "overflow-wrap" | "word-wrap" => Property::Wrap(OverflowWrap::parse(values)?),
        "letter-spacing" | "word-spacing" | "text-transform" | "text-indent" => {
            Property::Spacing(text_spacing::Property::parse(name, values)?)
        }
        "vertical-align" | "border-spacing" | "border-collapse" | "table-layout" => {
            Property::Table(table::Property::parse(name, values)?)
        }
        "float" => Property::Float(Float::parse(values)?),
        "display" => Property::Display(Choice::parse(values, false, Display::parse)?),
        "list-style" | "list-style-type" | "list-style-position" => {
            Property::List(list_style::Property::parse(name, values)?)
        }
        s if s.starts_with("text-decoration") => {
            Property::Decoration(decoration::Property::parse(name, values)?)
        }
        "color" => Property::Color(Choice::parse(values, true, Color::parse)?),
        s if s.starts_with("background") || s.starts_with("mask") => {
            Property::Background(backdrop::Property::parse(name, values)?)
        }
        s if s.starts_with("fill")
            || s.starts_with("stroke")
            || matches!(s, "clip-rule" | "stop-color" | "stop-opacity") =>
        {
            Property::Ink(ink::Property::parse(name, values)?)
        }
        "clear" | "visibility" | "opacity" | "box-shadow" | "object-fit" | "object-position"
        | "aspect-ratio" | "text-overflow" | "line-clamp" | "clip-path" => {
            Property::Extra(extra::Property::parse(name, values)?)
        }
        "content" | "counter-reset" | "counter-increment" => {
            Property::Content(generated::Property::parse(name, values)?)
        }
        "border-radius" => Property::Radius(radius::Radius::parse(values)?),
        s if s.starts_with("border") => Property::Border(BorderProperty::parse(name, values)?),
        s if s.starts_with("margin")
            || s.starts_with("padding")
            || matches!(s, "width" | "height") =>
        {
            Property::Dimension(DimensionProperty::parse(name, values)?)
        }
        s if s.starts_with("grid-")
            || matches!(
                s,
                "grid" | "justify-items" | "justify-self" | "place-items" | "place-self"
            ) =>
        {
            Property::Grid(grid::Property::parse(name, values)?)
        }
        // The flex module rejects every name that nobody above claimed.
        _ => Property::Flex(flex::Property::parse(name, values)?),
    })
}

impl Property {
    pub(super) fn apply(&self, style: &mut Specified, element: &str) {
        match *self {
            Property::Dimension(ref value) => value.apply(&mut style.dimensions),
            Property::Radius(v) => style.visual.get_or_insert_with(Default::default).radius = v,
            Property::Border(ref value) => value.apply(&mut style.border),
            Property::Text(ref value) => value.apply(&mut style.text, element),
            Property::InlineSize(value) => style.inline_size = value,
            Property::Sticky(ref value) => value.apply(style),
            Property::Limit(ref value) => value.apply(style),
            Property::Flex(value) => value.apply(style),
            Property::Grid(ref value) => value.apply(style),
            Property::Extra(ref value) => value.apply(style),
            Property::Content(ref value) => value.apply(style),
            Property::Position(value) => style.position = value,
            Property::Sizing(value) => style.sizing = value,
            Property::Overflow(value) => value.apply(style),
            Property::Wrap(value) => style.wrap = value,
            Property::Spacing(value) => value.apply(style),
            Property::Table(value) => value.apply(style),
            Property::Float(value) => style.float = value,
            Property::Display(value) => style.display = value,
            Property::List(value) => value.apply(style),
            Property::Decoration(ref value) => value.apply(style),
            Property::Color(ref value) => style.color = value.clone(),
            Property::Transform(value) => value.apply(style),
            Property::Background(ref value) => value.apply(style),
            Property::Ink(ref value) => value.apply(style),
            Property::Revert(value) => value.apply(style),
        }
    }
}
