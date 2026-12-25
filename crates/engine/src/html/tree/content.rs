//! Text, comments and the document type.
use super::*;
use crate::html::Quirks;

pub(super) fn space(c: u8) -> bool {
    matches!(c, b'\t' | b'\n' | b'\x0c' | b'\r' | b' ')
}

impl Builder {
    pub(super) fn text(&mut self, text: &mut String) -> Step {
        let blank = text.bytes().all(space);
        match self.mode {
            Mode::Initial
            | Mode::BeforeHtml
            | Mode::BeforeHead
            | Mode::InHead
            | Mode::HeadNoscript
            | Mode::AfterHead => {
                // The Standard keeps spaces around `head`. They never paint,
                // so every page would only pay for more nodes.
                let from = text.len()
                    - text
                        .trim_start_matches(|c: char| c.is_ascii() && space(c as u8))
                        .len();
                text.drain(..from);
                if text.is_empty() {
                    return Ok(Done);
                }
                self.advance()?;
                Ok(Again)
            }
            Mode::Text => self.insert_text(std::mem::take(text)),
            Mode::InTable | Mode::InRows | Mode::InRow
                if self
                    .current()
                    .is_some_and(|tag| tag.table_part() || tag == Tag::Template) =>
            {
                if blank {
                    return self.insert_text(std::mem::take(text));
                }
                self.fostered(|tree| tree.text_in_body(text))
            }
            Mode::InTable | Mode::InRows | Mode::InRow => {
                self.fostered(|tree| tree.text_in_body(text))
            }
            Mode::InColumns => self.text_in_columns(text),
            Mode::AfterBody | Mode::AfterAfterBody if !blank => {
                self.mode = Mode::InBody;
                Ok(Again)
            }
            _ => self.text_in_body(text),
        }
    }

    fn text_in_body(&mut self, text: &mut String) -> Step {
        self.reconstruct()?;
        self.insert_text(std::mem::take(text))
    }

    pub(super) fn comment(&mut self, comment: String) -> Result<(), ParseError> {
        let parent = match self.mode {
            Mode::Initial | Mode::BeforeHtml | Mode::AfterAfterBody => None,
            Mode::AfterBody => self.open.first(),
            _ => self.open.last(),
        };
        let parent = parent.map_or(self.document.root(), |entry| entry.id);
        self.document
            .insert_new(parent, None, NodeKind::Comment(comment))
            .map(|_| ())
    }

    pub(super) fn doctype(&mut self, name: String) -> Result<(), ParseError> {
        // Only the first one counts, and only ahead of any content.
        if self.mode == Mode::Initial {
            self.document.set_quirks(Quirks::of(&name));
            let root = self.document.root();
            self.document
                .insert_new(root, None, NodeKind::Doctype(name))?;
            self.mode = Mode::BeforeHtml;
        }
        Ok(())
    }
}
