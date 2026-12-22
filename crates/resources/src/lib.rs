//! Offline resource processing. Parsing a destination grants no authority to load it.
#![forbid(unsafe_code)]

mod address;
pub mod broker;
pub mod dns;
mod origin;
mod policy;
mod request;
mod response;
mod url;

pub use origin::Origin;
pub use policy::{MediaType, StaticError, StaticResponse};
pub use request::{Get, PinnedGet, RequestError, Subresource};
pub use response::{DocumentBudget, HttpError, Response, ResponseDecoder};
pub use url::{Url, UrlError};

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
}
