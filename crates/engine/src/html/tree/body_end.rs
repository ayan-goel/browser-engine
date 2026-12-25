//! End tags in the body.
use super::{Tag::*, *};

impl Builder {
    pub(super) fn end_in_body(&mut self, tag: Tag, name: &str) -> Step {
        match tag {
            Template => return self.end_template(),
            Body | Html => {
                // Open elements stay open, so later text still lands there.
                if self.has(Scope::Default, |tag| tag == Body) {
                    self.mode = Mode::AfterBody;
                    return Ok(if tag == Html { Again } else { Done });
                }
            }
            Address | Article | Aside | Blockquote | Button | Center | Details | Dialog | Dir
            | Div | Dl | Fieldset | Figcaption | Figure | Footer | Header | Hgroup | Listing
            | Main | Menu | Nav | Ol | Pre | Search | Section | Select | Summary | Ul | Dd | Dt => {
                self.close(Scope::Default, tag);
            }
            Li => {
                self.close(Scope::List, Li);
            }
            P => {
                if !self.close(Scope::Button, P) {
                    self.insert_implied(P)?;
                    self.pop();
                }
            }
            H1 | H2 | H3 | H4 | H5 | H6 => {
                // Any heading's end tag closes the heading that is open.
                if self.has(Scope::Default, Tag::heading) {
                    self.pop_until(Tag::heading);
                }
            }
            Applet | Marquee | Object => {
                if self.close(Scope::Default, tag) {
                    self.clear_to_marker();
                }
            }
            Form => self.end_form(),
            Br => return self.start_in_body(&mut Start::implied(Br)),
            tag if tag.formatting() => self.adopt(tag, name)?,
            _ => self.close_other(tag, name),
        }
        Ok(Done)
    }

    fn close(&mut self, scope: Scope, tag: Tag) -> bool {
        let found = self.has(scope, |known| known == tag);
        if found {
            self.pop_until(|known| known == tag);
        }
        found
    }

    fn end_form(&mut self) {
        if !self.templates.is_empty() {
            self.close(Scope::Default, Form);
            return;
        }
        let Some(at) = self.form.take().and_then(|id| self.position(id)) else {
            return;
        };
        if self.reaches(at) {
            self.imply_ends(None);
            // Misnested blocks inside stay open and keep their place.
            self.open.remove(at);
        }
    }
}
