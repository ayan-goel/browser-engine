use super::Client;
use crate::ipc::{Budget, Contract, Delivery, Error};
use resources::{Subresource, Url};
use std::sync::atomic::{AtomicBool, Ordering};

/// Origins one navigation may pass through. Sites commonly use two or three.
const MOVES: usize = 6;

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
        mut budget: Budget<'_>,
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
        let mut url = url;
        for _ in 0..MOVES {
            let slot = self.pool.wait(url.origin(), &budget)?;
            self.current = Some((document, slot));
            let result = self.channel.open(document, url.as_str(), &mut budget);
            self.release_after(result.as_ref().err());
            match result {
                // The old child is gone. Its reply chose an address, and
                // everything about that address is decided again from here.
                Err(Error::Moved(next)) => url = next,
                result => return result,
            }
        }
        Err(Error::Policy)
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
        self.fetch_ahead(document, role, target, &[], budget)
    }

    /// As [crate::ipc::Tab::fetch_ahead].
    pub fn fetch_ahead(
        &mut self,
        document: u64,
        role: Subresource,
        target: &str,
        later: &[&str],
        budget: Budget<'_>,
    ) -> Result<Delivery, Error> {
        let Some((active, _)) = &self.current else {
            return Err(Error::Stale);
        };
        if *active != document {
            return Err(Error::Stale);
        }
        let result = self
            .channel
            .fetch_ahead(document, role, target, later, budget);
        self.release_after(result.as_ref().err());
        result
    }

    /// The document receipt contains inline style blocks and an optional search grant.
    /// Only the live document that supplied them can read them back.
    pub fn style_blocks(&self, document: u64) -> Result<u8, Error> {
        self.current
            .as_ref()
            .filter(|(id, _)| *id == document)
            .and(self.channel.style_blocks)
            .ok_or(Error::Stale)
    }

    /// Read only this client's last [crate::ipc::Tab::terminal] evidence.
    pub fn terminal(&self, document: u64) -> Option<crate::ipc::Terminal> {
        self.channel.terminal(document)
    }

    /// Whether a child still belongs to this client, running or unconfirmed.
    pub fn occupied(&self) -> bool {
        self.channel.occupied()
    }

    pub fn close(&mut self) -> Result<(), Error> {
        let result = self.channel.close();
        self.release_after(result.as_ref().err());
        result
    }

    fn release_after(&mut self, failure: Option<&Error>) {
        // Close first. A load waiting for this slot must see the refusal.
        if self.pool.confirm.is_some()
            && matches!(failure, Some(Error::Untrusted | Error::Cleanup { .. }))
        {
            self.pool.closed.store(true, Ordering::Release);
        }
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
