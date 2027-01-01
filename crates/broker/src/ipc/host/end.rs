//! How a tab's child ends, and what is known about it afterwards.
use super::Tab;
use crate::ipc::{Cleanup, Error, Terminal};

impl Tab {
    pub(super) fn retire(&mut self, operation: Error) -> Error {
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

    fn cleanup(&mut self) -> Result<(), Cleanup> {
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
    pub fn terminal(&self, document: u64) -> Option<Terminal> {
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
