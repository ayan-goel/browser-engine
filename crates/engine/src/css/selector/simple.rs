use super::{Budget, Compound, Document, NodeId, Specificity, Token::*, trim};

/// A single fixture DOM test, with the same matching rules as the cascade.
pub struct SimpleSelector<'a>(Compound<'a>);

impl<'a> SimpleSelector<'a> {
    pub fn parse(source: &'a str) -> Option<Self> {
        // Allow the full attribute body plus its brackets. The stylesheet
        // scanner discards even an unterminated comment, so exclude comment
        // openers here before a malformed suffix can disappear.
        if source.len() > 514 || source.contains("/*") {
            return None;
        }
        let tokens = crate::css::token::tokenize(source);
        let mut rest = trim(&tokens);
        match rest {
            [Name(name) | Hash(name)] | [Delim('.'), Name(name)] if name.is_ascii() => {}
            [Brackets(_)] => {}
            _ => return None,
        }
        let part = Compound::parse(&mut rest, &mut Specificity::default(), &mut Budget::new())?;
        rest.is_empty().then_some(Self(part))
    }

    pub fn matches(&self, doc: &Document, id: NodeId) -> bool {
        self.0.matches(doc, id, None, 0)
    }
}
