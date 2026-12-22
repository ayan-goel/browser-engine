//! Offline decisions for a trusted shell harness. Only the shell supplies
//! selection, gesture and reply events. No page or IPC entry point exists.
#![forbid(unsafe_code)]

mod chooser;
mod documents;
mod downloads;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod transfers;

use std::rc::Rc;

use crate::profile::Mode;
pub use chooser::{Sample, Upload};
pub use documents::Document;
pub use downloads::{Progress, Quarantined};
use resources::Origin;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
    MockViewerHandoff,
    ChooseUpload,
    Download,
    Popup,
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    UserGesture,
    Unsolicited,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Deny,
    AllowOnce,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Background,
    Busy,
    Cancelled,
    Collision,
    Limit,
    Missing,
    SizeMismatch,
    Stale,
    Unapproved,
    UnsafeName,
    Unsolicited,
    Unsupported,
}

/// The displayed fields and reply identity are inseparable. They carry no
/// address path, fragment, title or caller-supplied description.
pub struct Prompt {
    document: Document,
    identity: Rc<Capability>,
}

impl Prompt {
    pub fn origin(&self) -> &Origin {
        self.document.origin()
    }

    pub fn mode(&self) -> Mode {
        self.document.mode()
    }

    pub fn capability(&self) -> Capability {
        *self.identity
    }
}

enum Phase {
    Asking,
    Approved,
    Chosen(Sample),
    Downloading(downloads::Stage),
}

struct Pending {
    identity: Rc<Capability>,
    phase: Phase,
}

#[derive(Default)]
pub struct Actions {
    documents: Vec<Document>,
    foreground: Option<Document>,
    pending: Option<Pending>,
    downloads: downloads::Shelf,
}

impl Actions {
    /// Report a fresh trusted input event synchronously. Unsolicited content
    /// cannot queue prompts or replace an outstanding decision.
    pub fn prompt(
        &mut self,
        document: &Document,
        capability: Capability,
        trigger: Trigger,
    ) -> Result<Prompt, Error> {
        self.require_gesture(document, trigger)?;
        match capability {
            Capability::MockViewerHandoff | Capability::ChooseUpload | Capability::Download => {}
            Capability::Popup | Capability::Unsupported => return Err(Error::Unsupported),
        }
        if self.pending.is_some() {
            return Err(Error::Busy);
        }
        let identity = Rc::new(capability);
        self.pending = Some(Pending {
            identity: identity.clone(),
            phase: Phase::Asking,
        });
        Ok(Prompt {
            document: document.clone(),
            identity,
        })
    }

    pub fn decide(
        &mut self,
        document: &Document,
        prompt: &Prompt,
        decision: Decision,
    ) -> Result<(), Error> {
        let pending = self.current(document, prompt)?;
        if !matches!(pending.phase, Phase::Asking) {
            return Err(Error::Stale);
        }
        match decision {
            Decision::AllowOnce => pending.phase = Phase::Approved,
            Decision::Deny => self.pending = None,
        }
        Ok(())
    }

    /// Receipt only. There is no target argument, app launch or URL dispatch.
    pub fn handoff(&mut self, document: &Document, prompt: &Prompt) -> Result<(), Error> {
        self.consume(document, prompt, Capability::MockViewerHandoff)?;
        Ok(())
    }

    /// Cancel only this request. A delayed cancellation cannot stop a retry.
    pub fn cancel(&mut self, document: &Document, prompt: &Prompt) -> Result<(), Error> {
        self.current(document, prompt)?;
        self.pending = None;
        Ok(())
    }

    fn require_gesture(&self, document: &Document, trigger: Trigger) -> Result<(), Error> {
        self.require_foreground(document)?;
        match trigger {
            Trigger::UserGesture => Ok(()),
            Trigger::Unsolicited => Err(Error::Unsolicited),
        }
    }

    fn consume(
        &mut self,
        document: &Document,
        prompt: &Prompt,
        capability: Capability,
    ) -> Result<Pending, Error> {
        let pending = self.current(document, prompt)?;
        if prompt.capability() != capability || !matches!(pending.phase, Phase::Approved) {
            return Err(Error::Unapproved);
        }
        // Consume before performing the action. Even a failed attempt must
        // never silently reuse a previous approval.
        self.pending.take().ok_or(Error::Stale)
    }

    fn current(&mut self, document: &Document, prompt: &Prompt) -> Result<&mut Pending, Error> {
        self.require_foreground(document)?;
        // INVARIANT: Matching origin and capability alone cannot authenticate
        // a reply. A stale handle keeps its original allocation alive.
        self.pending
            .as_mut()
            .filter(|work| {
                document == &prompt.document && Rc::ptr_eq(&work.identity, &prompt.identity)
            })
            .ok_or(Error::Stale)
    }
}
