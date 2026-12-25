//! Start tags in the body, where most of a page is.
use super::{Tag::*, *};

impl Builder {
    pub(super) fn start_in_body(&mut self, token: &mut Start) -> Step {
        match token.tag {
            Html | Body => return self.merge(token),
            Base | Basefont | Bgsound | Link | Meta | Noframes | Script | Style | Template
            | Title => {
                return self.start_in_head(token);
            }
            // Outside a table these have no meaning, and frames never load.
            Head | Caption | Col | Colgroup | Frame | Frameset | Tbody | Td | Tfoot | Th
            | Thead | Tr => return Ok(Done),
            A => {
                self.close_link(token)?;
                return self.insert_formatting(token);
            }
            Nobr => {
                self.reconstruct()?;
                if self.has(Scope::Default, |tag| tag == Nobr) {
                    self.adopt(Nobr, "nobr")?;
                }
                return self.insert_formatting(token);
            }
            tag if tag.formatting() => return self.insert_formatting(token),
            Form => return self.start_form(token),
            Li => self.close_item(|tag| tag == Li),
            Dd | Dt => self.close_item(|tag| matches!(tag, Dd | Dt)),
            Address | Article | Aside | Blockquote | Center | Details | Dialog | Dir | Div | Dl
            | Fieldset | Figcaption | Figure | Footer | Header | Hgroup | Listing | Main | Menu
            | Nav | Ol | P | Plaintext | Pre | Search | Section | Summary | Ul => self.close_p(),
            H1 | H2 | H3 | H4 | H5 | H6 => {
                self.close_p();
                if self.current().is_some_and(Tag::heading) {
                    self.pop();
                }
            }
            Table => {
                // Quirk: a table stays inside an open paragraph.
                if self.document.quirks() != crate::html::Quirks::Full {
                    self.close_p();
                }
                self.insert(token)?;
                self.mode = Mode::InTable;
                return Ok(Done);
            }
            Hr => {
                self.close_p();
                if self.has(Scope::Default, |tag| tag == Select) {
                    self.imply_ends(None);
                }
                self.insert_void(token)?;
                return Ok(Done);
            }
            Param | Source | Track => {
                self.insert_void(token)?;
                return Ok(Done);
            }
            Textarea | Iframe | Noembed => {
                self.insert_raw(token)?;
                return Ok(Done);
            }
            Rb | Rtc => self.close_ruby(None),
            Rp | Rt => self.close_ruby(Some(Rtc)),
            _ => return self.start_inline(token),
        }
        self.insert(token)?;
        Ok(Done)
    }

    /// Elements that sit in a line, and unknown ones, go inside whatever
    /// formatting is still in force.
    fn start_inline(&mut self, token: &mut Start) -> Step {
        match token.tag {
            Button => {
                if self.has(Scope::Default, |tag| tag == Button) {
                    self.pop_until(|tag| tag == Button);
                }
            }
            Input => {
                if self.has(Scope::Default, |tag| tag == Select) {
                    self.pop_until(|tag| tag == Select);
                }
            }
            Select => {
                // A second start tag only closes the first list.
                if self.has(Scope::Default, |tag| tag == Select) {
                    self.pop_until(|tag| tag == Select);
                    return Ok(Done);
                }
            }
            Option | Optgroup => self.close_option(token.tag),
            Xmp => self.close_p(),
            // A foreign element is recognized again by its tag. Only the
            // outermost one becomes an ordinary element, and so one box.
            Other if token.name == "svg" || token.name == "math" => {
                let svg = token.name == "svg";
                names::attributes(&mut token.attributes, svg);
                token.tag = if svg { SvgOther } else { MathOther };
            }
            Image => {
                token.tag = Img;
                Img.name().clone_into(&mut token.name);
            }
            _ => {}
        }
        self.reconstruct()?;
        match token.tag {
            Area | Br | Embed | Img | Input | Keygen | Wbr => {
                self.insert_void(token)?;
            }
            Xmp => self.insert_raw(token)?,
            SvgOther | MathOther if self.self_closing => {
                self.insert_void(token)?;
            }
            Applet | Marquee | Object => {
                self.insert(token)?;
                self.mark();
            }
            _ => {
                self.insert(token)?;
            }
        }
        Ok(Done)
    }

    fn close_option(&mut self, tag: Tag) {
        if self.has(Scope::Default, |tag| tag == Select) {
            self.imply_ends((tag == Option).then_some(Optgroup));
        } else if self.current() == Some(Option) {
            self.pop();
        }
    }

    fn close_ruby(&mut self, except: std::option::Option<Tag>) {
        if self.has(Scope::Default, |tag| tag == Ruby) {
            self.imply_ends(except);
        }
    }

    /// A repeated `html` or `body` tag adds attributes to the open element.
    fn merge(&mut self, token: &mut Start) -> Step {
        let at = usize::from(token.tag == Body);
        if self.templates.is_empty()
            && let Some(entry) = self.open.get(at)
            && entry.tag == token.tag
        {
            let id = entry.id;
            self.document
                .merge_attributes(id, std::mem::take(&mut token.attributes))?;
        }
        Ok(Done)
    }

    /// Links never nest. A second one ends the first even where the usual
    /// search cannot reach it, such as from inside a table.
    fn close_link(&mut self, token: &Start) -> Result<(), ParseError> {
        let Some(slot) = self.active_slot(|_, tag| tag == A) else {
            return Ok(());
        };
        let first = self.active[slot];
        self.adopt(A, &token.name)?;
        if let Some((id, _)) = first {
            if let Some(slot) = self.active_slot(|known, _| known == id) {
                self.active.remove(slot);
            }
            if let Some(at) = self.position(id) {
                self.open.remove(at);
            }
        }
        Ok(())
    }

    fn start_form(&mut self, token: &mut Start) -> Step {
        let nested = !self.templates.is_empty();
        if self.form.is_some() && !nested {
            return Ok(Done);
        }
        self.close_p();
        let entry = self.insert(token)?;
        if !nested {
            self.form = Some(entry.id);
        }
        Ok(Done)
    }

    /// End an earlier item of the same list. The search passes a `div` or a
    /// paragraph but stops at any other block, so an inner list never ends
    /// an outer item.
    fn close_item(&mut self, item: impl Fn(Tag) -> bool) {
        for at in (1..self.open.len()).rev() {
            self.steps += 1;
            let tag = self.open[at].tag;
            if item(tag) {
                self.open.truncate(at);
                break;
            }
            if tag.special() && !matches!(tag, Address | Div | P) {
                break;
            }
        }
        self.close_p();
    }
}
