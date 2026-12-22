use crate::supervisor::Worker;
use crate::{Error, Frame, Operation, Request};
use std::path::{Path, PathBuf};

/// Offline harness only. Call from a background thread because stop and
/// replacement synchronously reap the previous child before returning.
pub struct FixtureTab {
    executable: PathBuf,
    tab: u64,
    last: Option<Operation>,
    pending: Option<Worker>,
    frame: Option<Frame>,
}

impl FixtureTab {
    /// The harness supplies a fresh tab ID and an absolute, trusted test
    /// executable path. No wire message may influence either choice.
    pub fn new(tab: u64, executable: &Path) -> Result<Self, Error> {
        if tab == 0 || !executable.is_absolute() {
            return Err(Error::Unauthorized);
        }
        Ok(Self {
            executable: executable.to_owned(),
            tab,
            last: None,
            pending: None,
            frame: None,
        })
    }

    pub fn frame(&self) -> Option<&Frame> {
        self.frame.as_ref()
    }

    pub fn start(&mut self, id: Operation, request: Request) -> Result<(), Error> {
        let [tab, document, sequence] = id.ids();
        if tab != self.tab
            || self.last.is_some_and(|previous| {
                let [_, old_document, old_sequence] = previous.ids();
                document <= old_document || sequence <= old_sequence
            })
        {
            return Err(Error::Unauthorized);
        }
        Request::validate(request.width, request.html.len())?;
        // Burn both IDs even on launch failure. A retired operation must
        // never become eligible for publication through a later retry.
        self.last = Some(id);
        if let Some(worker) = self.pending.take() {
            worker.stop()?;
        }
        self.pending = Some(Worker::launch(&self.executable, id, request)?);
        Ok(())
    }

    fn take(&mut self, expected: Operation) -> Result<Worker, Error> {
        if self.last != Some(expected) {
            return Err(Error::Unauthorized);
        }
        self.pending.take().ok_or(Error::Unauthorized)
    }

    pub fn cancel(&mut self, id: Operation) -> Result<(), Error> {
        self.take(id)?.stop()
    }

    pub fn finish(&mut self, id: Operation) -> Result<(), Error> {
        // Taking the current worker is single-use. Failure consumes the
        // attempt but never displaces a previously committed frame.
        let frame = self.take(id)?.finish()?;
        self.frame = Some(frame);
        Ok(())
    }
}

impl Drop for FixtureTab {
    fn drop(&mut self) {
        if let Some(worker) = self.pending.take() {
            let _ = worker.stop();
        }
    }
}
