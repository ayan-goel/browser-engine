//! Offline resource processing. Parsing a destination grants no authority to load it.
#![forbid(unsafe_code)]

mod address;
mod origin;
mod request;
mod response;
mod url;

pub use origin::Origin;
pub use request::{Get, PinnedGet, RequestError, Subresource};
pub use response::{HttpError, Response, ResponseDecoder};
pub use url::{Url, UrlError};
