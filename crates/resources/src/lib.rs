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
