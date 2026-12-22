//! Host-side admission for single-document children. One pool is shared by
//! all windows. Each child issues at most one exchange at a time.
use crate::ipc::{Delivery, Error, Tab};
use resources::{Origin, Subresource, Url};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[cfg(test)]
mod tests;

pub struct Pool {
    path: PathBuf,
    next: AtomicU64,
    active: Mutex<Vec<Origin>>,
}

struct Slot<'a> {
    pool: &'a Pool,
    origin: Origin,
}

impl Pool {
    pub fn new(path: &Path) -> Result<Self, Error> {
        if !path.is_absolute() {
            return Err(Error::Denied);
        }
        Ok(Self {
            path: path.into(),
            next: AtomicU64::new(1),
            active: Mutex::new(Vec::new()),
        })
    }

    pub fn tab(&self) -> Result<Client<'_>, Error> {
        // IDs are unique for the life of the owner. No memory is published
        // through this counter, so ordering need only prevent reuse.
        let id = self
            .next
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| Error::Limit)?;
        Ok(Client {
            id,
            pool: self,
            channel: Tab::new(id, &self.path)?,
            current: None,
            last: 0,
        })
    }

    fn enter(&self, origin: &Origin) -> Result<Slot<'_>, Error> {
        // Check both ceilings under one short lock. Never hold it while
        // launching, waiting for a pipe, or terminating a worker.
        let mut active = self.active.lock().map_err(|_| Error::Denied)?;
        if active.len() >= 16 || active.iter().filter(|o| *o == origin).count() >= 8 {
            return Err(Error::Limit);
        }
        active.push(origin.clone());
        Ok(Slot {
            pool: self,
            origin: origin.clone(),
        })
    }
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        if let Ok(mut active) = self.pool.active.lock()
            && let Some(i) = active.iter().position(|o| o == &self.origin)
        {
            active.swap_remove(i);
        }
    }
}

pub struct Client<'a> {
    id: u64,
    pool: &'a Pool,
    // Drop the pipe and reap the child before releasing its capacity.
    channel: Tab,
    current: Option<(u64, Slot<'a>)>,
    last: u64,
}

impl Client<'_> {
    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn navigate(
        &mut self,
        document: u64,
        target: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        if document <= self.last {
            return Err(Error::Stale);
        }
        self.last = document;
        self.close()?;
        if stop.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        let url = Url::parse(target).map_err(|_| Error::Denied)?;
        if url.origin().scheme() != "https" {
            return Err(Error::Denied);
        }
        // A slot lasts through dependent fetches. Reserving while idle
        // sacrifices some throughput but also bounds the process count.
        let slot = self.pool.enter(url.origin())?;
        let result = self.channel.navigate(document, url.as_str(), stop)?;
        self.current = Some((document, slot));
        Ok(result)
    }

    /// A bodyless failure must match the document assembler as well as
    /// the private pipe. Reject drift before sending or spending a slot.
    pub fn fetch_next(
        &mut self,
        expected: [u64; 3],
        role: Subresource,
        target: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        if !self.channel.expects(expected) {
            return Err(Error::Stale);
        }
        self.fetch(expected[1], role, target, stop)
    }

    pub fn fetch(
        &mut self,
        document: u64,
        role: Subresource,
        target: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        let Some((active, _)) = &self.current else {
            return Err(Error::Stale);
        };
        if *active != document {
            return Err(Error::Stale);
        }
        let result = self.channel.fetch(document, role, target, stop);
        // A document-local miss retains the child. Terminal outcomes
        // require cleanup before a new document can claim this slot.
        if result.as_ref().is_err_and(|e| !e.local()) {
            self.close()?;
        }
        result
    }

    pub fn close(&mut self) -> Result<(), Error> {
        self.channel.close()?;
        self.current = None;
        Ok(())
    }
}
