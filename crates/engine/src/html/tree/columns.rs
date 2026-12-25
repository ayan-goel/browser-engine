//! Captions and column groups, which come before the rows of a table.
use super::{Tag::*, table::section, *};

impl Builder {
    fn close_caption(&mut self) -> bool {
        let found = self.in_table(Caption);
        if found {
            self.pop_until(|tag| tag == Caption);
            self.clear_to_marker();
            self.mode = Mode::InTable;
        }
        found
    }

    pub(super) fn start_in_caption(&mut self, token: &mut Start) -> Step {
        if section(token.tag) || matches!(token.tag, Td | Th | Tr) {
            return Ok(if self.close_caption() { Again } else { Done });
        }
        self.start_in_body(token)
    }

    pub(super) fn end_in_caption(&mut self, tag: Tag, name: &str) -> Step {
        match tag {
            Caption => {
                self.close_caption();
                Ok(Done)
            }
            Table => Ok(if self.close_caption() { Again } else { Done }),
            Body | Html | Td | Th | Tr => Ok(Done),
            tag if section(tag) => Ok(Done),
            _ => self.end_in_body(tag, name),
        }
    }

    fn close_columns(&mut self) -> bool {
        let found = self.current() == Some(Colgroup);
        if found {
            self.pop();
            self.mode = Mode::InTable;
        }
        found
    }

    pub(super) fn start_in_columns(&mut self, token: &mut Start) -> Step {
        match token.tag {
            Html => self.start_in_body(token),
            Col => {
                self.insert_void(token)?;
                Ok(Done)
            }
            Template => self.start_in_head(token),
            _ => Ok(if self.close_columns() { Again } else { Done }),
        }
    }

    pub(super) fn end_in_columns(&mut self, tag: Tag) -> Step {
        match tag {
            Colgroup => {
                self.close_columns();
                Ok(Done)
            }
            Col => Ok(Done),
            Template => self.end_template(),
            _ => Ok(if self.close_columns() { Again } else { Done }),
        }
    }

    pub(super) fn text_in_columns(&mut self, text: &mut String) -> Step {
        let blank = text.bytes().take_while(|&c| space(c)).count();
        if blank > 0 {
            let rest = text.split_off(blank);
            self.insert_text(std::mem::replace(text, rest))?;
        }
        if text.is_empty() {
            return Ok(Done);
        }
        Ok(if self.close_columns() { Again } else { Done })
    }
}
