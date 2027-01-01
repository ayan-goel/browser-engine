//! Controlled static loads driven exclusively by supplied answers, bytes and time.
//! The driver must advance the monotonic clock before delivering timed events.

mod delivery;
mod scheduling;
mod types;

use std::collections::HashMap;
use std::time::Duration;

use crate::policy::Demands;
use crate::{DocumentBudget, Get, ResponseDecoder, Subresource, Url};

pub use types::*;

// Bound retained origins and URL storage even if the driver never dispatches.
const MAX_DOCUMENTS: usize = 64;
const MAX_UNFINISHED: usize = 256;

#[derive(Default)]
pub struct Broker {
    documents: HashMap<DocumentId, Document>,
    pending: Vec<Fetch>,
    active: Vec<Flight>,
    now: Duration,
    mode: Mode,
}

// Fix the admitted intent for the scheduler's lifetime. A process built for
// synthetic peers can never be asked for a public load, or the reverse.
#[derive(Default)]
enum Mode {
    #[default]
    Controlled,
    Public,
}

#[derive(Default)]
struct Document {
    base: Option<Get>,
    budget: DocumentBudget,
    /// Empty on the controlled path, which refuses every policy field.
    demands: Demands,
}

struct Fetch {
    id: RequestId,
    get: Get,
    queued: Duration,
}

struct Flight {
    fetch: Fetch,
    dispatched: Duration,
    decoder: Option<ResponseDecoder>,
    queries: Option<crate::dns::Queries>,
}

impl Fetch {
    fn ticket(&self) -> Ticket {
        Ticket {
            request: self.id,
            hop: self.get.redirects(),
        }
    }
}

impl Broker {
    /// Schedule only deliberate public documents and their same-origin
    /// sheets and images. This selects policy and grants no I/O.
    pub fn public() -> Self {
        Self {
            mode: Mode::Public,
            ..Self::default()
        }
    }

    /// Supply the old generation to retire all of its work on acceptance.
    /// The shell owns any previously committed page and its history.
    pub fn navigate(
        &mut self,
        previous: Option<DocumentId>,
        intent: Intent,
        url: Url,
    ) -> Result<RequestId, BrokerError> {
        let plan = match (&self.mode, intent) {
            (Mode::Controlled, Intent::Controlled) => Get::document(url),
            (Mode::Public, Intent::Live) => Get::public_document(url),
            _ => return Err(BrokerError::Denied),
        };
        let get = plan.map_err(BrokerError::Request)?;
        if let Some(old) = previous {
            self.document(old)?;
        } else if self.documents.len() == MAX_DOCUMENTS {
            return Err(BrokerError::Capacity);
        }
        // Check space before invalidation. At capacity a replacement can
        // still reuse a slot if it actually retires an unfinished request.
        if self.full() && !self.work().any(|f| Some(f.id.document()) == previous) {
            return Err(BrokerError::Capacity);
        }
        let id = RequestId::allocate(None)?;
        if let Some(old) = previous {
            self.close(old)?;
        }
        self.documents.insert(id.document(), Document::default());
        self.queue(id, get);
        Ok(id)
    }

    /// Submit a critical sheet or visible image after accepting the document.
    pub fn enqueue(
        &mut self,
        document: DocumentId,
        kind: Subresource,
        reference: &str,
    ) -> Result<RequestId, BrokerError> {
        let parent = self.document(document)?;
        let base = parent.base.as_ref().ok_or(BrokerError::NotReady)?;
        if self.full() {
            return Err(BrokerError::Capacity);
        }
        let get = base
            .subresource(kind, reference)
            .map_err(BrokerError::Request)?;
        // INVARIANT: The page's own policy decides before anything outside
        // this process, including a resolver, can learn of the request.
        let page = base.url().origin();
        if !parent.demands.permits(kind, get.url(), page, false) {
            return Err(BrokerError::Forbidden);
        }
        let id = RequestId::allocate(Some(document))?;
        self.queue(id, get);
        Ok(id)
    }

    /// The permission belongs only to the committed public response.
    /// A pending or retired document cannot authorize a search.
    pub fn permits_search(&self, document: DocumentId) -> Result<bool, BrokerError> {
        let doc = self.document(document)?;
        doc.base.as_ref().ok_or(BrokerError::NotReady)?;
        Ok(matches!(self.mode, Mode::Public) && doc.demands.permits_search())
    }

    /// What the renderer may do with styles written in the page itself.
    pub fn style_blocks(&self, document: DocumentId) -> Result<u8, BrokerError> {
        let doc = self.document(document)?;
        doc.base.as_ref().ok_or(BrokerError::NotReady)?;
        Ok(doc.demands.style_blocks())
    }

    /// Whether the page's own scripts may run, as its final response says.
    pub fn permits_inline(&self, document: DocumentId) -> Result<bool, BrokerError> {
        let doc = self.document(document)?;
        doc.base.as_ref().ok_or(BrokerError::NotReady)?;
        Ok(matches!(self.mode, Mode::Public) && doc.demands.permits_inline())
    }

    /// INVARIANT: only final public HTML installs a base and its demands.
    /// A redirect, missing generation or controlled fixture cannot opt in.
    pub fn inline_script_policy(&self, document: DocumentId) -> Result<InlineScripts, BrokerError> {
        let doc = self.document(document)?;
        doc.base.as_ref().ok_or(BrokerError::NotReady)?;
        Ok(
            if matches!(self.mode, Mode::Public) && !doc.demands.blocks_inline_script() {
                InlineScripts::Candidate
            } else {
                InlineScripts::Blocked
            },
        )
    }

    pub fn decoded_bytes(&self, document: DocumentId) -> Result<usize, BrokerError> {
        Ok(self.document(document)?.budget.used())
    }

    fn document(&self, id: DocumentId) -> Result<&Document, BrokerError> {
        self.documents.get(&id).ok_or(BrokerError::Stale)
    }

    fn queue(&mut self, id: RequestId, get: Get) {
        self.pending.push(Fetch {
            id,
            get,
            queued: self.now,
        });
    }

    fn full(&self) -> bool {
        self.pending.len() + self.active.len() == MAX_UNFINISHED
    }

    fn work(&self) -> impl Iterator<Item = &Fetch> {
        self.pending
            .iter()
            .chain(self.active.iter().map(|a| &a.fetch))
    }

    pub fn close(&mut self, id: DocumentId) -> Result<(), BrokerError> {
        self.documents.remove(&id).ok_or(BrokerError::Stale)?;
        self.pending.retain(|f| f.id.document() != id);
        self.active.retain(|a| a.fetch.id.document() != id);
        Ok(())
    }

    /// Cancel the logical request, including any current redirect hop.
    pub fn cancel(&mut self, id: RequestId) -> Result<(), BrokerError> {
        if !self.work().any(|f| f.id == id) {
            return Err(BrokerError::Stale);
        }
        self.pending.retain(|f| f.id != id);
        self.active.retain(|a| a.fetch.id != id);
        self.retire_unready(id);
        Ok(())
    }

    fn retire_unready(&mut self, id: RequestId) {
        // A pending document admits no children. Its failure releases the
        // context, while a failed child must leave the accepted base intact.
        if self.documents[&id.document()].base.is_none() {
            self.documents.remove(&id.document());
        }
    }
}
