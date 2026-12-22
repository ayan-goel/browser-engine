use crate::exchange::Exchange;
use crate::supervisor::Worker;
use crate::{Error, Frame, Operation, RasterFrame, RasterRequest, Request};
use std::path::{Path, PathBuf};

pub type DiscoveryTab = Tab<crate::References>;

impl DiscoveryTab {
    pub fn start(&mut self, id: Operation, request: crate::Discovery) -> Result<(), Error> {
        self.replace(id, request)
    }
}

impl DiscoveryTab {
    pub fn scan(&mut self, id: Operation, request: crate::PageScan) -> Result<(), Error> {
        self.replace(id, request)
    }
}

pub type PageTab = Tab<crate::PageFrame>;

impl PageTab {
    pub fn start(&mut self, id: Operation, request: crate::PageRequest) -> Result<(), Error> {
        self.replace(id, request)
    }
}

pub type FixtureTab = Tab<Frame>;
pub type RasterTab = Tab<RasterFrame>;

impl FixtureTab {
    pub fn start(&mut self, id: Operation, request: Request) -> Result<(), Error> {
        self.replace(id, request)
    }
}

impl RasterTab {
    pub fn start(&mut self, id: Operation, request: RasterRequest) -> Result<(), Error> {
        self.replace(id, request)
    }
}

/// Offline harness only. Call from a background thread because stop and
/// replacement synchronously reap the previous child before returning.
pub struct Tab<F: Send + 'static> {
    executable: PathBuf,
    tab: u64,
    last: Option<Operation>,
    pending: Option<Worker<F>>,
    frame: Option<F>,
}

impl<F: Send + 'static> Tab<F> {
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

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn into_frame(mut self) -> Result<F, Error> {
        self.frame.take().ok_or(Error::Unauthorized)
    }

    pub fn frame(&self) -> Option<&F> {
        self.frame.as_ref()
    }

    fn replace(&mut self, id: Operation, request: impl Exchange<Output = F>) -> Result<(), Error> {
        // Another window of a v4 page belongs to the same document. Fixture
        // versions draw a document once, so a repeat there is a stale job.
        let repeats = request.repeats();
        let [tab, document, sequence] = id.ids();
        if tab != self.tab
            || self.last.is_some_and(|previous| {
                let [_, old_document, old_sequence] = previous.ids();
                document < old_document
                    || (document == old_document && !repeats)
                    || sequence <= old_sequence
            })
        {
            return Err(Error::Unauthorized);
        }
        request.preflight()?;
        // Burn both IDs even on launch failure. A retired operation must
        // never become eligible for publication through a later retry.
        self.last = Some(id);
        if let Some(worker) = self.pending.take() {
            worker.stop()?;
        }
        self.pending = Some(Worker::launch(&self.executable, id, request)?);
        Ok(())
    }

    fn take(&mut self, expected: Operation) -> Result<Worker<F>, Error> {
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

impl<F: Send + 'static> Drop for Tab<F> {
    fn drop(&mut self) {
        if let Some(worker) = self.pending.take() {
            let _ = worker.stop();
        }
    }
}
