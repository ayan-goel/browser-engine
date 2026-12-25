//! Tables. Omitted groups, rows and end tags are supplied, and anything a
//! table cannot hold moves in front of it.
use super::{Tag::*, *};

/// Tags that end a row, a cell or a caption to start another part.
pub(super) fn section(tag: Tag) -> bool {
    tag.row_group() || matches!(tag, Caption | Col | Colgroup)
}

impl Builder {
    pub(super) fn in_table(&mut self, tag: Tag) -> bool {
        self.has(Scope::Table, |known| known == tag)
    }

    /// Insert `tag` and read the next tags in `mode`.
    fn enter(&mut self, tag: Tag, mode: Mode) -> Step {
        self.insert_implied(tag)?;
        self.mode = mode;
        Ok(Again)
    }

    pub(super) fn start_in_table(&mut self, token: &mut Start) -> Step {
        match token.tag {
            Caption | Colgroup | Tbody | Tfoot | Thead => {
                self.pop_to(|tag| tag == Table);
                self.insert(token)?;
                self.mode = match token.tag {
                    Caption => {
                        self.mark();
                        Mode::InCaption
                    }
                    Colgroup => Mode::InColumns,
                    _ => Mode::InRows,
                };
                Ok(Done)
            }
            Col => {
                self.pop_to(|tag| tag == Table);
                self.enter(Colgroup, Mode::InColumns)
            }
            Td | Th | Tr => {
                self.pop_to(|tag| tag == Table);
                self.enter(Tbody, Mode::InRows)
            }
            Table => {
                if !self.in_table(Table) {
                    return Ok(Done);
                }
                self.pop_until(|tag| tag == Table);
                self.reset_mode();
                Ok(Again)
            }
            Style | Script | Template => self.start_in_head(token),
            Input
                if token
                    .attributes
                    .get("type")
                    .is_some_and(|kind| kind.eq_ignore_ascii_case("hidden")) =>
            {
                self.insert_void(token)?;
                Ok(Done)
            }
            Form => {
                // The element stays empty here. Fields in later cells still
                // belong to it, which is why it is remembered.
                let nested = !self.templates.is_empty();
                if nested || self.form.is_none() {
                    let entry = self.insert_void(token)?;
                    if !nested {
                        self.form = Some(entry.id);
                    }
                }
                Ok(Done)
            }
            _ => self.fostered(|tree| tree.start_in_body(token)),
        }
    }

    pub(super) fn end_in_table(&mut self, tag: Tag, name: &str) -> Step {
        match tag {
            Table => {
                if self.in_table(Table) {
                    self.pop_until(|tag| tag == Table);
                    self.reset_mode();
                }
                Ok(Done)
            }
            Body | Html | Td | Th | Tr => Ok(Done),
            tag if section(tag) => Ok(Done),
            Template => self.end_template(),
            _ => self.fostered(|tree| tree.end_in_body(tag, name)),
        }
    }

    fn close_rows(&mut self) -> bool {
        let found = self.has(Scope::Table, Tag::row_group);
        if found {
            self.pop_to(Tag::row_group);
            self.pop();
            self.mode = Mode::InTable;
        }
        found
    }

    pub(super) fn start_in_rows(&mut self, token: &mut Start) -> Step {
        match token.tag {
            Tr => {
                self.pop_to(Tag::row_group);
                self.insert(token)?;
                self.mode = Mode::InRow;
                Ok(Done)
            }
            Td | Th => {
                self.pop_to(Tag::row_group);
                self.enter(Tr, Mode::InRow)
            }
            tag if section(tag) => Ok(if self.close_rows() { Again } else { Done }),
            _ => self.start_in_table(token),
        }
    }

    pub(super) fn end_in_rows(&mut self, tag: Tag, name: &str) -> Step {
        match tag {
            Tbody | Tfoot | Thead => {
                if self.in_table(tag) {
                    self.close_rows();
                }
                Ok(Done)
            }
            Table => Ok(if self.close_rows() { Again } else { Done }),
            _ => self.end_in_table(tag, name),
        }
    }

    fn close_row(&mut self) -> bool {
        let found = self.in_table(Tr);
        if found {
            self.pop_to(|tag| tag == Tr);
            self.pop();
            self.mode = Mode::InRows;
        }
        found
    }

    pub(super) fn start_in_row(&mut self, token: &mut Start) -> Step {
        match token.tag {
            Td | Th => {
                self.pop_to(|tag| tag == Tr);
                self.insert(token)?;
                self.mark();
                self.mode = Mode::InCell;
                Ok(Done)
            }
            tag if tag == Tr || section(tag) => Ok(if self.close_row() { Again } else { Done }),
            _ => self.start_in_table(token),
        }
    }

    pub(super) fn end_in_row(&mut self, tag: Tag, name: &str) -> Step {
        match tag {
            Tr => {
                self.close_row();
                Ok(Done)
            }
            Table => Ok(if self.close_row() { Again } else { Done }),
            Tbody | Tfoot | Thead => {
                let open = self.in_table(tag) && self.close_row();
                Ok(if open { Again } else { Done })
            }
            _ => self.end_in_table(tag, name),
        }
    }

    fn close_cell(&mut self) {
        self.pop_until(Tag::cell);
        self.clear_to_marker();
        self.mode = Mode::InRow;
    }

    pub(super) fn start_in_cell(&mut self, token: &mut Start) -> Step {
        if token.tag.cell() || token.tag == Tr || section(token.tag) {
            self.close_cell();
            return Ok(Again);
        }
        self.start_in_body(token)
    }

    pub(super) fn end_in_cell(&mut self, tag: Tag, name: &str) -> Step {
        match tag {
            Td | Th => {
                if self.in_table(tag) {
                    self.close_cell();
                }
                Ok(Done)
            }
            Body | Caption | Col | Colgroup | Html => Ok(Done),
            Table | Tbody | Tfoot | Thead | Tr => {
                if !self.in_table(tag) {
                    return Ok(Done);
                }
                self.close_cell();
                Ok(Again)
            }
            _ => self.end_in_body(tag, name),
        }
    }
}
