#![forbid(unsafe_code)]
//! How a press changes a page in place. A section opens in its markup.
//! Other presses need the scripts of the page. Nothing of a page stays alive between
//! them. Each press repeats the run with everything that was pressed so far.
use super::Surface;
use crate::{Effect, Ticket};
use protocol::{MAX_PRESSES, ScriptReply, ScriptRequest};

/// What a repeated run needs, and the one that is under way.
pub(super) struct Presses {
    request: Box<ScriptRequest>,
    running: Option<u64>,
}

impl Presses {
    pub(super) fn running(&self) -> bool {
        self.running.is_some()
    }

    pub(super) fn bytes(&self) -> usize {
        let files = self.request.files.iter();
        let files = files.map(|(_, file)| file.as_ref().map_or(0, |(_, body)| body.len()));
        self.request.html.len() + files.sum::<usize>()
    }
}

impl Surface {
    /// Change one section in the copy of the page that later frames use.
    pub fn toggle(&mut self, place: usize) -> bool {
        // An answer on its way would describe the page as it was.
        if self.halted
            || self.running.is_some()
            || !protocol::toggle_section(&mut self.packet.0.html, place)
        {
            return false;
        }
        self.changed();
        true
    }

    /// Keep the frames on screen until the first one of the changed page.
    fn changed(&mut self) {
        self.stale.append(&mut self.held);
        (self.height, self.right, self.title) = (None, None, None);
    }

    pub fn answers_presses(&mut self, request: Option<Box<ScriptRequest>>) {
        self.presses = request.map(|request| Presses {
            request,
            running: None,
        });
    }

    pub fn pressing(&self, ticket: Ticket) -> bool {
        let running = self.presses.as_ref().and_then(|presses| presses.running);
        self.document == ticket.document && running == Some(ticket.operation)
    }

    /// Run the page's scripts again with one more press. A second press
    /// waits for the first, whose answer could move what it meant.
    pub fn press(&mut self, number: u32) -> Option<Effect> {
        let presses = self.presses.as_mut()?;
        let full = presses.request.presses.len() == MAX_PRESSES;
        if self.halted || presses.running.is_some() || full {
            return None;
        }
        let operation = self.renders.allocate()?;
        presses.running = Some(operation);
        presses.request.presses.push(number);
        Some(Effect::Script {
            ticket: Ticket {
                document: self.document,
                operation,
            },
            request: presses.request.clone(),
        })
    }

    /// Show what the press made of the page. Its files stay as they are, and
    /// nothing is asked of the site. Call only for the pressing ticket.
    pub fn pressed(&mut self, reply: Option<ScriptReply>) -> bool {
        let Some(presses) = &mut self.presses else {
            return false;
        };
        presses.running = None;
        let Some(ScriptReply::Document(html)) = reply else {
            // The next run must not repeat a press that led nowhere.
            presses.request.presses.pop();
            return false;
        };
        if self.halted || html == self.packet.0.html {
            return false;
        }
        self.packet.0.html = html;
        // A frame on its way shows the page as it was.
        self.running = None;
        self.changed();
        true
    }
}
