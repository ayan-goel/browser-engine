//! Templates, which may hold table parts without a table around them.
use super::{Tag::*, *};

impl Builder {
    /// The content stays below the element. Style hides it, and no selector
    /// or script interface in this engine offers a separate fragment.
    pub(super) fn start_template(&mut self, token: &mut Start) -> Result<(), ParseError> {
        self.insert(token)?;
        self.mark();
        self.mode = Mode::InTemplate;
        self.templates.push(Mode::InTemplate);
        Ok(())
    }

    pub(super) fn start_in_template(&mut self, token: &mut Start) -> Step {
        let mode = match token.tag {
            Base | Basefont | Bgsound | Link | Meta | Noframes | Script | Style | Template
            | Title => {
                return self.start_in_head(token);
            }
            Caption | Colgroup | Tbody | Tfoot | Thead => Mode::InTable,
            Col => Mode::InColumns,
            Tr => Mode::InRows,
            Td | Th => Mode::InRow,
            _ => Mode::InBody,
        };
        // The first element decides how the rest is read.
        if let Some(last) = self.templates.last_mut() {
            *last = mode;
        }
        self.mode = mode;
        Ok(Again)
    }

    pub(super) fn end_template(&mut self) -> Step {
        if self.templates.pop().is_some() {
            self.pop_until(|tag| tag == Template);
            self.clear_to_marker();
            self.reset_mode();
        }
        Ok(Done)
    }

    /// Choose the mode for whatever is open after a table or template ends.
    pub(super) fn reset_mode(&mut self) {
        for at in (0..self.open.len()).rev() {
            self.steps += 1;
            self.mode = match self.open[at].tag {
                Td | Th => Mode::InCell,
                Tr => Mode::InRow,
                Tbody | Thead | Tfoot => Mode::InRows,
                Caption => Mode::InCaption,
                Colgroup => Mode::InColumns,
                Table => Mode::InTable,
                Template => self.templates.last().copied().unwrap_or(Mode::InBody),
                Head => Mode::InHead,
                Body => Mode::InBody,
                Html => Mode::AfterHead,
                _ => continue,
            };
            return;
        }
    }
}
