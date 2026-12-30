use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{MediaType, RequestError, StaticError, Subresource, Url};

/// A final response header decision only. The candidate still requires
/// document checks, a verified worker and a separate active launch path.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InlineScripts {
    #[default]
    Blocked,
    Candidate,
}

/// Only the trusted offline driver can label synthetic input as controlled.
/// Live means one navigation the user asked for in trusted chrome. A page,
/// a timer and a form can never produce it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Intent {
    Controlled,
    Live,
    Submission,
    Callback,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DocumentId(u64);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RequestId {
    document: DocumentId,
    serial: u64,
}

impl RequestId {
    pub(super) fn allocate(document: Option<DocumentId>) -> Result<Self, BrokerError> {
        // INVARIANT: An event surviving broker teardown must never alias a new
        // request in this process. Only uniqueness needs synchronization.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let serial = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| BrokerError::IdExhausted)?;
        Ok(Self {
            document: document.unwrap_or(DocumentId(serial)),
            serial,
        })
    }

    pub fn document(self) -> DocumentId {
        self.document
    }
}

/// Stable request identity plus the current hop. Never reuse on redirect.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Ticket {
    pub(super) request: RequestId,
    pub(super) hop: u8,
}

impl Ticket {
    pub fn request(self) -> RequestId {
        self.request
    }
}

#[derive(Debug)]
pub struct Dispatch {
    pub ticket: Ticket,
    pub url: Url,
    pub kind: Option<Subresource>,
}

#[derive(Debug)]
pub enum Completion {
    Redirect(Url),
    /// A document redirect to another origin. This broker's document is
    /// over. The owner may open the new address as a document of its own.
    Moved(Url),
    Loaded(Resource),
}

pub struct Resource {
    pub request: RequestId,
    pub url: Url,
    pub media: MediaType,
    pub body: Vec<u8>,
}

impl fmt::Debug for Resource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Keep payload and URL details out of diagnostics, including test logs.
        f.debug_struct("Resource")
            .field("request", &self.request)
            .field("media", &self.media)
            .field("body_len", &self.body.len())
            .finish()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Failure {
    pub request: RequestId,
    pub error: BrokerError,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BrokerError {
    Denied,
    Capacity,
    IdExhausted,
    Stale,
    NotReady,
    NotPinned,
    AlreadyPinned,
    Resolving,
    Dns(crate::dns::Error),
    ClockReversed,
    HeaderTimeout,
    TotalTimeout,
    Transport,
    Request(RequestError),
    Response(StaticError),
    /// The accepted document forbids this load.
    Forbidden,
}

impl From<StaticError> for BrokerError {
    fn from(error: StaticError) -> Self {
        match error {
            StaticError::Request(error) => Self::Request(error),
            _ => Self::Response(error),
        }
    }
}
