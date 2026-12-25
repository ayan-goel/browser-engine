//! Tree construction from the HTML Standard, section 13.2.6. Modules follow
//! its insertion modes. ADR 248 lists the parts left out.
use std::collections::BTreeMap;

use super::{
    Document, NodeId, NodeKind, ParseError,
    token::{Token, Tokens},
};

mod active;
mod adopt;
mod body;
mod body_end;
mod columns;
mod content;
mod foreign;
mod head;
mod insert;
mod names;
mod open;
mod table;
mod tag;
mod template;
#[cfg(test)]
mod tests;

use active::Active;
use content::space;
use open::Open;
use tag::{Scope, Tag};

type Attributes = BTreeMap<String, String>;

// Scope checks, reopened formatting and moved nodes all walk lists whose
// length the page controls. An 8 MiB page of ordinary markup stays well
// below this, and a hostile one is refused instead of taking minutes.
const MAX_STEPS: usize = 1 << 24;

// Reopening an element copies its attributes. Without a total, one long
// attribute could be copied into every later paragraph.
const MAX_COPIED: usize = 4 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Initial,
    BeforeHtml,
    BeforeHead,
    InHead,
    HeadNoscript,
    AfterHead,
    InBody,
    Text,
    InTable,
    InCaption,
    InColumns,
    InRows,
    InRow,
    InCell,
    InTemplate,
    AfterBody,
    AfterAfterBody,
}

/// `Again` hands the same token to the mode that is now current.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    Done,
    Again,
}
use Flow::*;

type Step = Result<Flow, ParseError>;

struct Start {
    tag: Tag,
    name: String,
    attributes: Attributes,
}

impl Start {
    fn new(name: String, attributes: Attributes) -> Self {
        Self {
            tag: Tag::of(&name),
            name,
            attributes,
        }
    }

    /// An element that the page left out.
    fn implied(tag: Tag) -> Self {
        Self {
            tag,
            name: tag.name().to_owned(),
            attributes: Attributes::new(),
        }
    }
}

pub(super) fn build(mut source: Tokens<'_>) -> Result<Document, ParseError> {
    let mut tree = Builder::new()?;
    loop {
        let token = source.next()?;
        let done = token == Token::Eof;
        tree.self_closing = source.self_closing();
        tree.feed(token)?;
        source.set_foreign(tree.in_foreign());
        if done {
            return Ok(tree.document);
        }
    }
}

struct Builder {
    document: Document,
    // Open elements from `html` inward. Misnested markup can leave this
    // order different from the ancestors in the tree.
    open: Vec<Open>,
    active: Vec<Active>,
    mode: Mode,
    // Where a text-only element returns to.
    original: Mode,
    templates: Vec<Mode>,
    head: Option<NodeId>,
    form: Option<NodeId>,
    foster: bool,
    skip_line_feed: bool,
    self_closing: bool,
    steps: usize,
    copied: usize,
}

impl Builder {
    fn new() -> Result<Self, ParseError> {
        Ok(Self {
            document: Document::new()?,
            open: Vec::new(),
            active: Vec::new(),
            mode: Mode::Initial,
            original: Mode::Initial,
            templates: Vec::new(),
            head: None,
            form: None,
            foster: false,
            skip_line_feed: false,
            self_closing: false,
            steps: 0,
            copied: 0,
        })
    }

    fn feed(&mut self, token: Token) -> Result<(), ParseError> {
        // Only a newline directly after the tag is an authoring convenience.
        let strip = std::mem::take(&mut self.skip_line_feed);
        if self.is_foreign(&token) {
            return self.foreign(token);
        }
        match token {
            Token::Start(name, attributes) => {
                let mut token = Start::new(name, attributes);
                self.skip_line_feed = matches!(token.tag, Tag::Pre | Tag::Listing | Tag::Textarea);
                self.dispatch(|tree| tree.start(&mut token))
            }
            Token::End(name) => {
                let tag = Tag::of(&name);
                self.dispatch(|tree| tree.end(tag, &name))
            }
            Token::Text(mut text) => {
                if strip && text.starts_with('\n') {
                    text.remove(0);
                }
                if text.is_empty() {
                    return Ok(());
                }
                self.dispatch(|tree| tree.text(&mut text))
            }
            Token::Comment(comment) => self.comment(comment),
            Token::Doctype(name) => self.doctype(name),
            Token::Eof => self.dispatch(Self::finish),
        }
    }

    /// Repeat one token until a mode consumes it. The Standard's transitions
    /// end on their own, and the budget also stops a mistake in them.
    fn dispatch(&mut self, mut step: impl FnMut(&mut Self) -> Step) -> Result<(), ParseError> {
        loop {
            self.steps += 1;
            let flow = step(self)?;
            // One step visits at most the open elements a few times and one
            // child list, so checking between steps bounds the total.
            if self.steps > MAX_STEPS {
                return Err(ParseError::Limit("tree steps"));
            }
            if flow == Done {
                return Ok(());
            }
        }
    }

    fn start(&mut self, token: &mut Start) -> Step {
        match self.mode {
            Mode::Initial | Mode::BeforeHtml | Mode::BeforeHead => self.start_before_head(token),
            Mode::InHead => self.start_in_head(token),
            Mode::HeadNoscript => self.start_in_noscript(token),
            Mode::AfterHead => self.start_after_head(token),
            Mode::InBody | Mode::Text => self.start_in_body(token),
            Mode::InTable => self.start_in_table(token),
            Mode::InCaption => self.start_in_caption(token),
            Mode::InColumns => self.start_in_columns(token),
            Mode::InRows => self.start_in_rows(token),
            Mode::InRow => self.start_in_row(token),
            Mode::InCell => self.start_in_cell(token),
            Mode::InTemplate => self.start_in_template(token),
            Mode::AfterBody | Mode::AfterAfterBody => {
                if token.tag == Tag::Html {
                    return self.start_in_body(token);
                }
                self.mode = Mode::InBody;
                Ok(Again)
            }
        }
    }

    fn end(&mut self, tag: Tag, name: &str) -> Step {
        match self.mode {
            Mode::Initial | Mode::BeforeHtml | Mode::BeforeHead => self.end_before_head(tag),
            Mode::InHead => self.end_in_head(tag),
            Mode::HeadNoscript => self.end_in_noscript(tag),
            Mode::AfterHead => self.end_after_head(tag),
            Mode::InBody => self.end_in_body(tag, name),
            Mode::Text => {
                // The tokenizer sends no other end tag before this one.
                self.pop();
                self.mode = self.original;
                Ok(Done)
            }
            Mode::InTable => self.end_in_table(tag, name),
            Mode::InCaption => self.end_in_caption(tag, name),
            Mode::InColumns => self.end_in_columns(tag),
            Mode::InRows => self.end_in_rows(tag, name),
            Mode::InRow => self.end_in_row(tag, name),
            Mode::InCell => self.end_in_cell(tag, name),
            Mode::InTemplate => match tag {
                Tag::Template => self.end_template(),
                _ => Ok(Done),
            },
            Mode::AfterBody if tag == Tag::Html => {
                self.mode = Mode::AfterAfterBody;
                Ok(Done)
            }
            Mode::AfterBody | Mode::AfterAfterBody => {
                self.mode = Mode::InBody;
                Ok(Again)
            }
        }
    }

    /// The end of the input supplies whatever the page left out.
    fn finish(&mut self) -> Step {
        match self.mode {
            Mode::Initial
            | Mode::BeforeHtml
            | Mode::BeforeHead
            | Mode::InHead
            | Mode::HeadNoscript
            | Mode::AfterHead => self.advance()?,
            Mode::Text => {
                self.pop();
                self.mode = self.original;
            }
            _ if !self.templates.is_empty() => return self.end_template().map(|_| Again),
            _ => return Ok(Done),
        }
        Ok(Again)
    }
}
