use super::{NodeId, Reader};
use crate::history::Navigation;
use ::resources::{RequestError, StaticError, broker::BrokerError};
use std::sync::Arc;

pub(crate) mod prepare;
use prepare::Load;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Ticket {
    tab: NodeId,
    generation: u64,
    hop: u8,
}

pub(crate) enum LoadFailure {
    // The offline broker has no certificate channel. Only a compiled test
    // reply can exercise this diagnosis until a reviewed transport exists.
    #[cfg(any(test, feature = "navigation-probe"))]
    Certificate,
    Broker(BrokerError),
}

impl From<BrokerError> for LoadFailure {
    fn from(error: BrokerError) -> Self {
        Self::Broker(error)
    }
}

pub(super) struct FailedRead {
    pub(super) address: String,
    pub(super) retry: u64,
    plan: Option<Navigation>,
}

pub(super) struct Pending {
    id: Ticket,
    nav: Navigation,
    // Only the reader holds a strong reference. Dropping this slot on close,
    // stop or replacement revokes queued preparation without a worker join.
    active: Option<Arc<()>>,
}

impl Pending {
    fn needs_document(&self, current: &super::Page) -> bool {
        self.nav.reloading() || !self.nav.entry.page.same_document(current)
    }
}

impl Reader {
    pub(super) fn provision(&mut self, nav: Navigation) -> Option<Ticket> {
        // INVARIANT: Retire the previous generation even on exhaustion. Reuse
        // would let a delayed completion consume a newer history movement.
        self.pending = None;
        let Some(generation) = self.generation.checked_add(1) else {
            self.error = Some("Navigation limit reached. Open a new tab.".into());
            return None;
        };
        self.generation = generation;
        let id = Ticket {
            tab: self.tab,
            generation,
            hop: 0,
        };
        self.pending = Some(Pending {
            id,
            nav,
            active: None,
        });
        Some(id)
    }

    /// This label is provisional. Only snapshot() supplies a committed address.
    pub(crate) fn pending(&self) -> Option<(Ticket, &str)> {
        let slot = self.pending.as_ref()?;
        Some((slot.id, slot.nav.entry.page.url.as_str()))
    }

    /// Dispatch the initial ticket once with None. A redirect must name the
    /// active hop and resolve against its destination, never the visible page.
    pub(crate) fn dispatch(&mut self, id: Ticket, redirect: Option<&str>) -> Option<Load> {
        let slot = self.pending.as_mut().filter(|slot| slot.id == id)?;
        if slot.active.is_some() != redirect.is_some() {
            return None;
        }
        if let Some(location) = redirect {
            // A same-document move has no request that could issue a redirect.
            if !slot.needs_document(&self.history.current.page) {
                return None;
            }
            // Keep the S03 redirect budget even for in-memory fixture hops.
            if id.hop >= 5 {
                self.fail(id, BrokerError::Request(RequestError::RedirectLimit));
                return None;
            }
            let Ok(page) = slot.nav.entry.page.destination(location) else {
                self.fail(id, BrokerError::Denied);
                return None;
            };
            slot.nav.entry.page = page;
            slot.id.hop += 1;
        }

        let page = &slot.nav.entry.page;
        let replace = slot.needs_document(&self.history.current.page);
        #[cfg(any(test, feature = "navigation-probe"))]
        if replace {
            self.requests += 1;
        }
        let active = slot.active.insert(Arc::new(()));
        Some(Load {
            id: slot.id,
            active: Arc::downgrade(active),
            page: replace.then(|| page.clone()),
            // Move the single candidate into one worker. A stopped or failed
            // job costs a future miss and cannot return data to a newer plan.
            previous: if replace && slot.nav.restoring() && slot.id.hop == 0 {
                self.previous.take()
            } else {
                None
            },
            width: self.viewport.width(),
            #[cfg(test)]
            parses: self.parses.clone(),
        })
    }

    // A fragment uses the existing document. Finish it in the input turn
    // so it cannot wait behind replacement jobs or consume a worker slot.
    pub(crate) fn finish_local(&mut self, id: Ticket, measure: super::Measure<'_>) {
        if self
            .pending
            .as_ref()
            .is_some_and(|slot| !slot.needs_document(&self.history.current.page))
            && let Some(load) = self.dispatch(id, None)
            && let Some(result) = load.prepare(measure)
        {
            self.commit(result, measure);
        }
    }

    fn retire(&mut self, id: Ticket) -> Option<Pending> {
        if self.pending()?.0 != id {
            return None;
        }
        self.pending.take()
    }

    pub(crate) fn cancel(&mut self, id: Ticket) -> bool {
        self.retire(id).is_some()
    }

    pub(super) fn retry(&mut self, token: u64) -> Option<Ticket> {
        // A delayed button must not retire newer work. Only the original
        // history movement can be consumed and it gets a fresh generation.
        if token == 0 || self.pending.is_some() || self.failure.as_ref()?.retry != token {
            return None;
        }
        let plan = self.failure.take()?.plan?;
        self.error = None;
        self.provision(plan)
    }

    pub(crate) fn fail(&mut self, id: Ticket, error: impl Into<LoadFailure>) -> bool {
        let Some(slot) = self.retire(id) else {
            return false;
        };
        // Use trusted diagnostics only. A late error cannot dismiss newer work
        // or present a worker-supplied string as a browser message.
        use LoadFailure::Broker;
        let reason = error.into();
        // INVARIANT: Only an admitted, undecorated fixture read can retain
        // its history plan. Never save a rejected address, redirect or
        // fragment for replay. A certificate refusal has no override.
        let url = &slot.nav.entry.page.url;
        let eligible = id.hop == 0
            && url.fragment().is_none()
            && matches!(
                reason,
                Broker(
                    BrokerError::Transport
                        | BrokerError::NotReady
                        | BrokerError::Response(StaticError::Status(_))
                )
            );
        self.failure = Some(FailedRead {
            address: url.document_key().to_owned(),
            retry: if eligible { id.generation } else { 0 },
            plan: eligible.then_some(slot.nav),
        });
        self.error = Some(match reason {
            #[cfg(any(test, feature = "navigation-probe"))]
            LoadFailure::Certificate => "Certificate verification failed.".into(),
            Broker(BrokerError::Response(StaticError::Status(code))) => {
                format!("HTTP error {code}.")
            }
            Broker(BrokerError::Transport) => "The connection failed.".into(),
            Broker(BrokerError::Request(RequestError::RedirectLimit)) => {
                "Too many redirects.".into()
            }
            Broker(BrokerError::Denied) => "Destination refused. Open a bundled page.".into(),
            _ => "Page loading failed.".into(),
        });
        true
    }
}
