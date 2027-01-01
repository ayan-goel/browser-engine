//! Offline resource processing. Parsing a destination grants no authority to load it.
#![forbid(unsafe_code)]

mod address;
pub mod broker;
mod csp;
pub use csp::Policies;
pub mod dns;
mod origin;
mod outbound;
pub use outbound::outbound;
mod policy;
mod request;
mod response;
mod search;
mod site;
pub use search::Search;
pub use site::same_site;
mod url;

pub use origin::Origin;
pub use policy::{MediaType, StaticError, StaticResponse};
pub use request::{Get, PinnedGet, RequestError, Subresource};
pub use response::{DocumentBudget, HttpError, Response, ResponseDecoder};
pub use url::{Url, UrlError};

/// What one page may weigh between the services. The broker's pipe and the
/// renderer's packet must agree, or a page passes one only to fail the other.
pub mod page {
    /// INVARIANT: Only a final public HTML receipt can grant the shell
    /// permission to offer search. The renderer sees only bits zero and one.
    pub const SEARCH: u8 = 0x40;

    /// INVARIANT: Only a final public HTML receipt can say that the page's
    /// header policies let its inline scripts run. The renderer never sees it.
    pub const INLINE: u8 = 0x20;

    /// The document alone, as UTF-8.
    pub const HTML: usize = 2 << 20;
    /// All stylesheets of a page together, so also any one of them.
    pub const SHEET: usize = 2 << 20;
    /// One script or one reply to a script.
    pub const SCRIPT: usize = 4 << 20;
    /// Every delivered body. The renderer's packet also holds names and
    /// headers, so it can still refuse the last part of a full page.
    pub const PACKET: usize = 12 << 20;
    /// One reference, in the document's own spelling.
    pub const NAME: usize = 2048;
}

/// The same address policy as literals and answers, for a connector that
/// rechecks its numeric peer immediately before opening a socket.
pub fn permits_peer(address: std::net::IpAddr) -> bool {
    address::check_public(address).is_ok()
}

/// A complete reply for one exchange. The caller must still check the active
/// generation before committing a prepared frame or changing browser history.
pub struct Delivery {
    pub tab: u64,
    pub document: u64,
    pub sequence: u64,
    pub role: Option<Subresource>,
    pub final_url: Url,
    pub media: MediaType,
    pub body: Vec<u8>,
}

impl Delivery {
    /// Keep the controlled host, child and document assembler on one
    /// fixture origin. A local fragment is never part of the wire request.
    pub fn permits_fixture(url: &Url) -> bool {
        url.origin().host() == "fixture.test"
            && url.origin().port() == Some(443)
            && !url.request_target().contains('?')
    }

    /// A public document keeps its query because the user or the origin
    /// itself supplied it. The query stays out of history and diagnostics.
    pub fn permits_public(url: &Url) -> bool {
        url.origin().scheme() == "https" && !dns::is_literal(url.origin().host())
    }
}
