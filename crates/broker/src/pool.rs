//! Host-side admission for single-document children. One pool is shared by
//! all windows. Each child issues at most one exchange at a time.
use crate::ipc::{Budget, Contract, Delivery, Error, Process, Tab};
use resources::{Origin, Subresource, Url};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

#[cfg(test)]
mod tests;

pub struct Pool {
    contract: Contract,
    path: PathBuf,
    next: AtomicU64,
    active: Mutex<Vec<Reservation>>,
}

struct Reservation {
    origin: Origin,
    quarantine: Option<Process>,
}

struct Slot<'a> {
    pool: &'a Pool,
    origin: Origin,
    pending: Option<Process>,
}

impl Pool {
    pub fn new(path: &Path) -> Result<Self, Error> {
        Self::under(Contract::Fixture, path)
    }

    /// The app's pool. A load over a ceiling waits for a slot inside its own
    /// deadline, because a person who opens many pages of one site asked for
    /// all of them.
    pub fn public(path: &Path) -> Result<Self, Error> {
        Self::under(Contract::Public, path)
    }

    fn under(contract: Contract, path: &Path) -> Result<Self, Error> {
        if !path.is_absolute() {
            return Err(Error::Denied);
        }
        Ok(Self {
            contract,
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
        self.client(id)
    }

    /// For an owner that already issues tab numbers and never reuses them.
    pub fn client(&self, id: u64) -> Result<Client<'_>, Error> {
        Ok(Client {
            id,
            pool: self,
            channel: Tab::under(self.contract, id, &self.path)?,
            current: None,
            last: 0,
        })
    }

    fn wait(&self, origin: &Origin, budget: &Budget<'_>) -> Result<Slot<'_>, Error> {
        loop {
            match self.enter(origin) {
                Err(Error::Limit) if self.contract == Contract::Public => {
                    // The caller's stop has no condition variable to signal,
                    // so notice it at the same interval as a blocked pipe.
                    budget.check()?;
                    std::thread::sleep(Duration::from_millis(5));
                }
                result => return result,
            }
        }
    }

    fn enter(&self, origin: &Origin) -> Result<Slot<'_>, Error> {
        // Check both ceilings under one short lock. Never hold it while
        // launching, waiting for a pipe, or terminating a worker.
        let mut active = self.active.lock().map_err(|_| Error::Denied)?;
        if active.len() >= 16
            || active
                .iter()
                .filter(|entry| &entry.origin == origin)
                .count()
                >= 8
        {
            return Err(Error::Limit);
        }
        active.push(Reservation {
            origin: origin.clone(),
            quarantine: None,
        });
        Ok(Slot {
            pool: self,
            origin: origin.clone(),
            pending: None,
        })
    }
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        // Reservations within an origin are interchangeable until one
        // takes over an unfinished wait. Quarantine lasts through pool drop.
        let mut active = self.pool.active.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = active
            .iter()
            .position(|entry| entry.origin == self.origin && entry.quarantine.is_none())
        {
            if self.pending.is_some() {
                active[i].quarantine = self.pending.take();
            } else {
                active.swap_remove(i);
            }
        }
    }
}

pub struct Client<'a> {
    id: u64,
    pool: &'a Pool,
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
        self.navigate_with(document, target, Budget::within(stop, self.pool.contract))
    }

    pub fn navigate_with(
        &mut self,
        document: u64,
        target: &str,
        budget: Budget<'_>,
    ) -> Result<Delivery, Error> {
        if document <= self.last {
            return Err(Error::Stale);
        }
        self.last = document;
        self.close()?;
        budget.check()?;
        let url = Url::parse(target).map_err(|_| Error::Denied)?;
        if url.origin().scheme() != "https" {
            return Err(Error::Denied);
        }
        if self.pool.contract == Contract::Public {
            // A refused destination must not wait behind admitted ones.
            self.pool.contract.admit(&url)?;
        }
        // A slot lasts through dependent fetches. Reserving while idle
        // sacrifices some throughput but also bounds the process count.
        let slot = self.pool.wait(url.origin(), &budget)?;
        self.current = Some((document, slot));
        let result = self.channel.navigate_with(document, url.as_str(), budget);
        self.release_if_idle();
        result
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
        let budget = Budget::within(stop, self.pool.contract);
        self.fetch_with(document, role, target, budget)
    }

    pub fn fetch_with(
        &mut self,
        document: u64,
        role: Subresource,
        target: &str,
        budget: Budget<'_>,
    ) -> Result<Delivery, Error> {
        let Some((active, _)) = &self.current else {
            return Err(Error::Stale);
        };
        if *active != document {
            return Err(Error::Stale);
        }
        let result = self.channel.fetch_with(document, role, target, budget);
        self.release_if_idle();
        result
    }

    /// Whether a child still belongs to this client, running or unconfirmed.
    pub fn occupied(&self) -> bool {
        self.channel.occupied()
    }

    pub fn close(&mut self) -> Result<(), Error> {
        let result = self.channel.close();
        self.release_if_idle();
        result
    }

    fn release_if_idle(&mut self) {
        // An abnormal exit is a failure with a confirmed wait. A failed
        // wait, including during the first navigation, still occupies a slot.
        if !self.channel.occupied() {
            self.current = None;
        }
    }
}

impl Drop for Client<'_> {
    fn drop(&mut self) {
        if let Err(Error::Cleanup { failure, .. }) = self.close() {
            if let Some((_, slot)) = &mut self.current {
                slot.pending = self.channel.pending.take();
            }
            failure.report_on_drop();
        }
    }
}
