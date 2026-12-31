use super::attribute::Attribute;
use crate::css::token::{Token::*, trim};
use crate::html::{Document, NodeId, NodeKind, Quirks};

/// A single fixture DOM test, with the same matching rules as the cascade.
pub struct SimpleSelector<'a>(Test<'a>);

enum Test<'a> {
    Tag(&'a str),
    Id(&'a str),
    Class(&'a str),
    Attribute(Attribute<'a>),
}

impl<'a> SimpleSelector<'a> {
    pub fn parse(source: &'a str) -> Option<Self> {
        // Allow the full attribute body plus its brackets. The stylesheet
        // scanner discards even an unterminated comment, so exclude comment
        // openers here before a malformed suffix can disappear.
        if source.len() > 514 || source.contains("/*") {
            return None;
        }
        let tokens = crate::css::token::tokenize(source);
        Some(Self(match *trim(&tokens) {
            [Name(name)] if name.is_ascii() => Test::Tag(name),
            [Hash(name)] if name.is_ascii() && crate::css::token::identifier(name) => {
                Test::Id(name)
            }
            [Delim('.'), Name(name)] if name.is_ascii() => Test::Class(name),
            [Brackets(body)] => Test::Attribute(Attribute::parse(body)?),
            _ => return None,
        }))
    }

    pub fn matches(&self, doc: &Document, id: NodeId) -> bool {
        let Some(NodeKind::Element { name, attributes }) = doc.get(id).map(|node| &node.kind)
        else {
            return false;
        };
        // Quirk: class and ID selectors ignore ASCII case.
        let fold = doc.quirks() == Quirks::Full;
        let same = |a: &str, b: &str| a == b || fold && a.eq_ignore_ascii_case(b);
        match &self.0 {
            Test::Tag(tag) => tag.eq_ignore_ascii_case(name),
            Test::Id(id) => attributes.get("id").is_some_and(|value| same(value, id)),
            Test::Class(class) => attributes
                .get("class")
                .is_some_and(|list| list.split_ascii_whitespace().any(|c| same(c, class))),
            Test::Attribute(test) => test.matches(attributes),
        }
    }
}
