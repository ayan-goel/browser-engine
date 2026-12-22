use super::wire::{Action, FRAME, Phase, Reply, Request};

/// The one document a tab may show. Numbers only rise, so a retired
/// document cannot become current again under a reused number.
#[derive(Default)]
pub struct Slot {
    document: u32,
    operation: u32,
    waiting: bool,
    frame: Option<Vec<u8>>,
    commits: usize,
}

impl Slot {
    /// Retire the current document and its pixels before any new work.
    pub fn open(&mut self) -> Request {
        self.retire();
        self.document = self.document.checked_add(1).expect("documents exhausted");
        self.operation = 0;
        self.issue(Action::Open).unwrap()
    }

    /// Refuse every later reply without starting another document.
    pub fn retire(&mut self) {
        self.waiting = false;
        self.frame = None;
    }

    /// Allow one outstanding operation, which also bounds queued frames.
    pub fn issue(&mut self, action: Action) -> Option<Request> {
        if self.waiting || self.document == 0 {
            return None;
        }
        self.operation = self.operation.checked_add(1)?;
        self.waiting = true;
        Some(Request {
            document: self.document,
            operation: self.operation,
            action,
        })
    }

    /// INVARIANT: a refused reply changes no pixel, count or pending state.
    pub fn deliver(&mut self, reply: Reply, pixels: Vec<u8>) -> bool {
        if !self.waiting
            || (reply.document, reply.operation) != (self.document, self.operation)
            || pixels.len() != if reply.painted { FRAME } else { 0 }
        {
            return false;
        }
        if reply.phase == Phase::Done {
            self.waiting = false;
            if reply.painted {
                self.frame = Some(pixels);
                self.commits += 1;
            }
        }
        true
    }

    pub fn document(&self) -> u32 {
        self.document
    }

    pub fn commits(&self) -> usize {
        self.commits
    }

    pub fn frame(&self) -> Option<&[u8]> {
        self.frame.as_deref()
    }
}
