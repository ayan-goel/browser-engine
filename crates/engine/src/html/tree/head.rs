//! Everything ahead of the body, and elements that only the head expects.
use super::{Tag::*, *};

impl Builder {
    /// Supply the element that the current mode was waiting for.
    pub(super) fn advance(&mut self) -> Result<(), ParseError> {
        self.mode = match self.mode {
            Mode::Initial => {
                // A page without a document type predates the Standard.
                self.document.set_quirks(crate::html::Quirks::Full);
                Mode::BeforeHtml
            }
            Mode::BeforeHtml => {
                self.insert_implied(Html)?;
                Mode::BeforeHead
            }
            Mode::BeforeHead => {
                self.head = Some(self.insert_implied(Head)?.id);
                Mode::InHead
            }
            Mode::HeadNoscript => {
                self.pop();
                Mode::InHead
            }
            Mode::InHead => {
                self.pop();
                Mode::AfterHead
            }
            Mode::AfterHead => {
                self.insert_implied(Body)?;
                Mode::InBody
            }
            other => other,
        };
        Ok(())
    }

    fn give_way(&mut self) -> Step {
        self.advance()?;
        Ok(Again)
    }

    pub(super) fn start_before_head(&mut self, token: &mut Start) -> Step {
        match (self.mode, token.tag) {
            (Mode::BeforeHtml, Html) => {
                self.insert(token)?;
                self.mode = Mode::BeforeHead;
            }
            (Mode::BeforeHead, Html) => return self.start_in_body(token),
            (Mode::BeforeHead, Head) => {
                self.head = Some(self.insert(token)?.id);
                self.mode = Mode::InHead;
            }
            _ => return self.give_way(),
        }
        Ok(Done)
    }

    pub(super) fn end_before_head(&mut self, tag: Tag) -> Step {
        if matches!(tag, Head | Body | Html | Br) {
            return self.give_way();
        }
        Ok(Done)
    }

    /// Body and table modes also send metadata, scripts and templates here.
    pub(super) fn start_in_head(&mut self, token: &mut Start) -> Step {
        match token.tag {
            Html => return self.start_in_body(token),
            Head => {}
            Base | Basefont | Bgsound | Link | Meta => {
                self.insert_void(token)?;
            }
            Title | Style | Script | Noframes => self.insert_raw(token)?,
            Noscript => {
                // Pages run without scripts, so the content is ordinary.
                self.insert(token)?;
                self.mode = Mode::HeadNoscript;
            }
            Template => self.start_template(token)?,
            _ => return self.give_way(),
        }
        Ok(Done)
    }

    /// Open an element whose content the tokenizer hands over as text.
    pub(super) fn insert_raw(&mut self, token: &mut Start) -> Result<(), ParseError> {
        self.insert(token)?;
        self.original = self.mode;
        self.mode = Mode::Text;
        Ok(())
    }

    pub(super) fn end_in_head(&mut self, tag: Tag) -> Step {
        match tag {
            Head | Body | Html | Br => {
                self.advance()?;
                Ok(if tag == Head { Done } else { Again })
            }
            Template => self.end_template(),
            _ => Ok(Done),
        }
    }

    pub(super) fn start_in_noscript(&mut self, token: &mut Start) -> Step {
        match token.tag {
            Html | Basefont | Bgsound | Link | Meta | Noframes | Style => self.start_in_head(token),
            Head | Noscript => Ok(Done),
            _ => self.give_way(),
        }
    }

    pub(super) fn end_in_noscript(&mut self, tag: Tag) -> Step {
        match tag {
            Noscript => {
                self.advance()?;
                Ok(Done)
            }
            Br => self.give_way(),
            _ => Ok(Done),
        }
    }

    pub(super) fn start_after_head(&mut self, token: &mut Start) -> Step {
        match token.tag {
            Html => self.start_in_body(token),
            Body => {
                self.insert(token)?;
                self.mode = Mode::InBody;
                Ok(Done)
            }
            // Frames never load, so their tags leave nothing behind.
            Head | Frameset | Frame => Ok(Done),
            Base | Basefont | Bgsound | Link | Meta | Noframes | Script | Style | Template
            | Title => {
                let Some(id) = self.head else {
                    return self.give_way();
                };
                // Late metadata still belongs to the head. Reopen it just
                // for this element, which may itself stay open.
                self.open.push(Open {
                    id,
                    tag: Head,
                    depth: 2,
                });
                let flow = self.start_in_head(token);
                if let Some(at) = self.position(id) {
                    self.open.remove(at);
                }
                flow
            }
            _ => self.give_way(),
        }
    }

    pub(super) fn end_after_head(&mut self, tag: Tag) -> Step {
        match tag {
            Template => self.end_template(),
            Body | Html | Br => self.give_way(),
            _ => Ok(Done),
        }
    }
}
