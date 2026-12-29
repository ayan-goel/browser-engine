//! Per-service immutable snapshots. A page gets no path or publisher choice.
use super::{Current, refresh};
use crate::ipc::{self, Budget, Confirm, Error};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub(crate) struct Source {
    parent: PathBuf,
    installed: &'static [u8],
    held: Mutex<Option<Current>>,
}

impl Source {
    pub fn new(parent: &Path, installed: &'static [u8]) -> Result<Self, Error> {
        if !parent.is_absolute()
            || installed.is_empty()
            || installed.len() as u64 > super::MAX_RECORD
        {
            return Err(Error::Denied);
        }
        Ok(Self {
            parent: parent.to_owned(),
            installed,
            held: Mutex::new(None),
        })
    }

    pub fn current(
        &self,
        tool: &Path,
        confirm: Confirm,
        budget: &mut Budget<'_>,
    ) -> Result<Arc<[u8]>, Error> {
        // Never hold an app thread waiting for a second tab's publisher
        // transaction. Each caller retains its own Stop and timeout.
        let mut held = loop {
            budget.check()?;
            match self.held.try_lock() {
                Ok(guard) => break guard,
                Err(std::sync::TryLockError::Poisoned(_)) => return Err(Error::Untrusted),
                Err(std::sync::TryLockError::WouldBlock) => {
                    std::thread::sleep(std::time::Duration::from_millis(5))
                }
            }
        };
        if let Some(data) = held.as_ref() {
            match data.trust.check() {
                Ok(()) => return Ok(data.record.clone()),
                Err(tls::Error::Clock) => return Err(Error::Certificate),
                Err(_) => {}
            }
        }
        // Retire the expired set before the first fetch. Preserve a failed
        // worker identity or wait as a terminal pool failure.
        *held = None;
        let mut failed = None;
        let next = refresh(&self.parent, self.installed, |file| {
            ipc::retrieve(tool, confirm, file, budget).map_err(|error| {
                failed = Some(error);
                tls::Error::Certificate
            })
        });
        let data = next.map_err(|_| failed.unwrap_or(Error::Certificate))?;
        budget.check()?;
        let record = data.record.clone();
        *held = Some(data);
        Ok(record)
    }
}
