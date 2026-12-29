//! Host-side admission for single-document children. One pool is shared by
//! all windows. Each child issues at most one exchange at a time.
use crate::ipc::{Budget, Confirm, Contract, Error, Process, Tab};
use crate::security::Source;
use resources::Origin;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

mod client;
#[cfg(test)]
mod tests;

pub struct Pool {
    contract: Contract,
    path: PathBuf,
    confirm: Option<Confirm>,
    security: Option<Arc<Source>>,
    closed: AtomicBool,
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

    /// The same pool for the signed service. Each child stays suspended
    /// until `confirm` accepts its running image. A refused image or an
    /// unclean end closes the pool for good.
    pub fn confirmed(path: &Path, confirm: Confirm) -> Result<Self, Error> {
        Ok(Self {
            confirm: Some(confirm),
            ..Self::under(Contract::Public, path)?
        })
    }

    /// The signed HTTPS service supplies both paths from its own bundle
    /// and sandbox. Neither the client nor a web document selects them.
    pub fn browser(
        path: &Path,
        confirm: Confirm,
        parent: &Path,
        installed: &'static [u8],
    ) -> Result<Self, Error> {
        let mut pool = Self::confirmed(path, confirm)?;
        pool.security = Some(Arc::new(Source::new(parent, installed)?));
        Ok(pool)
    }

    fn under(contract: Contract, path: &Path) -> Result<Self, Error> {
        if !path.is_absolute() {
            return Err(Error::Denied);
        }
        Ok(Self {
            contract,
            path: path.into(),
            confirm: None,
            security: None,
            closed: AtomicBool::new(false),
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
            channel: Tab::under(self.contract, id, &self.path)?
                .confirming(self.confirm)
                .security(self.security.clone()),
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
        // Read under the lock. The slot of a failed child is returned only
        // after its owner has closed the pool.
        if self.closed.load(Ordering::Acquire) {
            return Err(Error::Untrusted);
        }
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
