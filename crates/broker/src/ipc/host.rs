use super::wire::{ATTEMPTS, Id, URL_LIMIT};
use super::worker::Worker;
use super::{Budget, Confirm, Contract, Delivery, Error, Process, Subresource, Url};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// Use a fresh tab number, the trusted program's path and a background thread.
pub struct Tab {
    contract: Contract,
    path: PathBuf,
    confirm: Option<Confirm>,
    security: Option<std::sync::Arc<crate::security::Source>>,
    tab: u64,
    last: u64,
    worker: Option<Worker>,
    child_document: u64,
    terminal: Option<super::Terminal>,
    pub(crate) pending: Option<Process>,
    base: Option<Url>,
    pub(crate) style_blocks: Option<u8>,
    attempts: u64,
    /// The last child ended by naming another origin for this document.
    moved: bool,
}

impl Tab {
    pub fn new(tab: u64, executable: &Path) -> Result<Self, Error> {
        Self::under(Contract::Fixture, tab, executable)
    }

    pub(crate) fn under(contract: Contract, tab: u64, executable: &Path) -> Result<Self, Error> {
        if !executable.is_absolute() || tab == 0 {
            return Err(Error::Denied);
        }
        Ok(Self {
            contract,
            path: executable.into(),
            confirm: None,
            security: None,
            tab,
            last: 0,
            worker: None,
            child_document: 0,
            terminal: None,
            pending: None,
            base: None,
            style_blocks: None,
            attempts: 0,
            moved: false,
        })
    }

    /// Hold every later child until `confirm` accepts its running image.
    /// Fixed for the life of the tab. No failure selects another launch.
    pub(crate) fn confirming(mut self, confirm: Option<Confirm>) -> Self {
        self.confirm = confirm;
        self
    }

    pub(crate) fn security(
        mut self,
        source: Option<std::sync::Arc<crate::security::Source>>,
    ) -> Self {
        self.security = source;
        self
    }

    pub fn navigate(
        &mut self,
        document: u64,
        url: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        self.navigate_with(document, url, Budget::within(stop, self.contract))
    }

    pub fn navigate_with(
        &mut self,
        document: u64,
        url: &str,
        mut budget: Budget<'_>,
    ) -> Result<Delivery, Error> {
        self.open(document, url, &mut budget)
    }

    pub(crate) fn open(
        &mut self,
        document: u64,
        url: &str,
        budget: &mut Budget<'_>,
    ) -> Result<Delivery, Error> {
        // INVARIANT: A generation is used once, except that a redirect to
        // another origin continues the same one in a child of its own.
        let continues = std::mem::take(&mut self.moved) && document == self.last;
        if document <= self.last && !continues {
            return Err(Error::Stale);
        }
        // Burn the generation before launch. Failure cannot restore old
        // authority or permit an automatic retry with the same identity.
        self.last = document;
        self.close()?;
        budget.check()?;
        if !(1..=URL_LIMIT).contains(&url.len()) {
            return Err(Error::Limit);
        }
        // Reject before launch. Only the canonical document key crosses
        // the pipe, even when the trusted caller supplies a fragment.
        let url = Url::parse(url).map_err(|_| Error::Denied)?;
        self.contract.admit(&url)?;
        let id = Id::first(self.contract, self.tab, document)?;
        budget.check()?;
        // A maintenance operation uses this slot and deadline. Only its
        // fixed file identity reaches the worker, never this requested URL.
        let record = if let Some(source) = &self.security {
            let confirm = self.confirm.ok_or(Error::Untrusted)?;
            Some(source.current(&self.path, confirm, budget)?)
        } else {
            None
        };
        budget.check()?;
        let child = super::launch::spawn(&self.path, id, self.confirm.is_some())?;
        self.terminal = None;
        let worker = self.worker.insert(Worker {
            id,
            child,
            remaining: self.contract.total(),
        });
        self.attempts = 0;
        if let Some(confirm) = self.confirm
            && let Err(error) = worker.admit(confirm, budget)
        {
            return Err(self.retire(error));
        }
        if let Some(bytes) = record
            && let Err(error) = worker.install(&bytes, budget)
        {
            return Err(self.retire(error));
        }
        let delivery = self
            .exchange(None, url.document_key(), &url, budget)
            .inspect_err(|error| self.moved = matches!(error, Error::Moved(_)))?;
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
        self.fetch_with(
            document,
            kind,
            reference,
            Budget::within(stop, self.contract),
        )
    }

    pub fn fetch_with(
        &mut self,
        document: u64,
        kind: Subresource,
        reference: &str,
        mut budget: Budget<'_>,
    ) -> Result<Delivery, Error> {
        if document != self.last {
            return Err(Error::Stale);
        }
        let base = self.base.as_ref().ok_or(Error::Stale)?;
        if let Err(error) = budget.check() {
            return Err(self.retire(error));
        }
        // Count local refusals against the same budget. Only transmitted
        // requests advance the child sequence, keeping the pipe in sync.
        if self.attempts >= ATTEMPTS || !(1..=self.contract.reference()).contains(&reference.len())
        {
            return Err(self.retire(Error::Limit));
        }
        self.attempts += 1;
        let initial = self.contract.resolve(base, reference)?;
        let name = reference.split('#').next().unwrap();
        if name.is_empty() {
            return Err(Error::Denied);
        }
        let worker = self.worker.as_mut().ok_or(Error::Stale)?;
        worker.id = worker.id.next()?;
        self.exchange(Some(kind), name, &initial, &mut budget)
    }

    #[cfg(test)]
    pub(super) fn test_exchange(
        &mut self,
        worker: Worker,
        target: &str,
        mut budget: Budget<'_>,
    ) -> Result<Delivery, Error> {
        self.last = worker.id.document;
        self.worker = Some(worker);
        self.exchange(None, target, &Url::parse(target).unwrap(), &mut budget)
    }

    fn exchange(
        &mut self,
        kind: Option<Subresource>,
        target: &str,
        initial: &Url,
        budget: &mut Budget<'_>,
    ) -> Result<Delivery, Error> {
        let worker = self.worker.as_mut().ok_or(Error::Stale)?;
        let result = worker.exchange(kind, target, initial.origin(), budget);
        match budget.accept(result) {
            Ok((delivery, blocks)) => {
                if kind.is_none() {
                    self.style_blocks = Some(blocks);
                }
                worker.remaining -= delivery.body.len();
                Ok(delivery)
            }
            Err(error) if kind.is_some() && error.local_to(self.contract) => Err(error),
            Err(error) => Err(self.retire(error)),
        }
    }

    fn retire(&mut self, operation: Error) -> Error {
        match self.cleanup() {
            Ok(()) => operation,
            Err(failure) => Error::Cleanup {
                operation: Some(Box::new(operation)),
                failure,
            },
        }
    }

    pub fn close(&mut self) -> Result<(), Error> {
        self.cleanup().map_err(|failure| Error::Cleanup {
            operation: None,
            failure,
        })
    }

    fn cleanup(&mut self) -> Result<(), super::Cleanup> {
        // INVARIANT: Revoke all fetch authority before the first wait.
        // Keep the pipes until shutdown to avoid inducing a spurious SIGPIPE,
        // then discard both even if a later close must finish the wait.
        self.base = None;
        self.style_blocks = None;
        let _pipes = self.worker.take().map(|worker| {
            // Replacement already spent the next generation. Keep the
            // retiring worker's identity through delayed cleanup.
            self.child_document = worker.id.document;
            self.pending = Some(worker.child.process);
            (worker.child.input, worker.child.output)
        });
        let Some(process) = &mut self.pending else {
            return Ok(());
        };
        let result = process.terminate();
        if process.reaped() {
            self.terminal = process.terminal();
            // INVARIANT: A slot returns only on this worker's own final
            // status and usage. Without usage it stays charged for good.
            if self.terminal.is_some() {
                self.pending = None;
            }
        }
        result
    }

    /// Last child's checked measurements, until the next launch on this tab.
    /// The document must match even when a failed replacement spent a newer ID.
    pub fn terminal(&self, document: u64) -> Option<super::Terminal> {
        self.terminal.filter(|_| self.child_document == document)
    }

    pub(crate) fn occupied(&self) -> bool {
        self.worker.is_some() || self.pending.is_some()
    }
}

impl Drop for Tab {
    fn drop(&mut self) {
        if let Err(failure) = self.cleanup()
            && self.pending.is_none()
        {
            failure.report_on_drop();
        }
    }
}
