use super::wire::{ATTEMPTS, Id, REFERENCE_LIMIT, TOTAL, URL_LIMIT};
use super::worker::Worker;
use super::{Delivery, Error, Subresource, Url, controlled};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

/// Controlled harness only. Use a fresh tab number, an absolute path to
/// the trusted example and a background thread. Keep committed frames in
/// the caller and recheck the foreground generation before installing them.
pub struct Tab {
    path: PathBuf,
    tab: u64,
    last: u64,
    worker: Option<Worker>,
    base: Option<Url>,
    attempts: u64,
}

impl Tab {
    pub fn new(tab: u64, executable: &Path) -> Result<Self, Error> {
        if !executable.is_absolute() || tab == 0 {
            return Err(Error::Denied);
        }
        Ok(Self {
            path: executable.into(),
            tab,
            last: 0,
            worker: None,
            base: None,
            attempts: 0,
        })
    }

    pub fn navigate(
        &mut self,
        document: u64,
        url: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        if document <= self.last {
            return Err(Error::Stale);
        }
        // Burn the generation before launch. Failure cannot restore old
        // authority or permit an automatic retry with the same identity.
        self.last = document;
        self.close()?;
        if stop.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        if !(1..=URL_LIMIT).contains(&url.len()) {
            return Err(Error::Limit);
        }
        // Reject before launch. Only the canonical document key crosses
        // the pipe, even when the trusted caller supplies a fragment.
        let url = Url::parse(url).map_err(|_| Error::Denied)?;
        controlled(&url)?;
        let id = Id::first(self.tab, document)?;
        let child = Command::new(&self.path)
            .arg("--child")
            .arg(self.tab.to_string())
            .arg(document.to_string())
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        self.worker = Some(Worker {
            id,
            child,
            remaining: TOTAL,
        });
        self.attempts = 0;
        let delivery = self.exchange(None, url.document_key(), &url, stop)?;
        self.base = Some(delivery.final_url.clone());
        Ok(delivery)
    }

    pub(crate) fn expects(&self, [tab, document, sequence]: [u64; 3]) -> bool {
        // Compare identity only. The fetch path must still retire the
        // worker and release its slot when an attempt exceeds the cap.
        self.worker.as_ref().is_some_and(|worker| {
            worker.id.tab == tab
                && worker.id.document == document
                && worker.id.sequence.checked_add(1) == Some(sequence)
        })
    }

    pub fn fetch(
        &mut self,
        document: u64,
        kind: Subresource,
        reference: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        if document != self.last {
            return Err(Error::Stale);
        }
        let base = self.base.as_ref().ok_or(Error::Stale)?;
        if stop.load(Ordering::Acquire) {
            self.close()?;
            return Err(Error::Cancelled);
        }
        // Count local refusals against the same budget. Only transmitted
        // requests advance the child sequence, keeping the pipe in sync.
        if self.attempts >= ATTEMPTS || !(1..=REFERENCE_LIMIT).contains(&reference.len()) {
            self.close()?;
            return Err(Error::Limit);
        }
        self.attempts += 1;
        let initial = base.join(reference).map_err(|_| Error::Denied)?;
        controlled(&initial)?;
        let name = reference.split('#').next().unwrap();
        if name.is_empty() || initial.origin() != base.origin() {
            return Err(Error::Denied);
        }
        let worker = self.worker.as_mut().ok_or(Error::Stale)?;
        worker.id = worker.id.next()?;
        self.exchange(Some(kind), name, &initial, stop)
    }

    fn exchange(
        &mut self,
        kind: Option<Subresource>,
        target: &str,
        initial: &Url,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        let worker = self.worker.as_mut().ok_or(Error::Stale)?;
        let result = worker.exchange(kind, target, initial.origin(), stop);
        // Stop can race the I/O thread's final join after a complete reply.
        if stop.load(Ordering::Acquire) {
            self.close()?;
            return Err(Error::Cancelled);
        }
        match &result {
            Ok(delivery) => worker.remaining -= delivery.body.len(),
            Err(error) if kind.is_some() && error.local() => {}
            // A broken or stopped pipe loses synchronization. Never reuse it
            // for another request, even if a late reply was already buffered.
            Err(_) => self.close()?,
        }
        result
    }

    pub fn close(&mut self) -> Result<(), Error> {
        self.base = None;
        if let Some(mut worker) = self.worker.take() {
            worker.terminate()?;
        }
        Ok(())
    }
}

impl Drop for Tab {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
