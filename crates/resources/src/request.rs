use std::net::{IpAddr, SocketAddr};

use crate::{Url, UrlError, address::check_public};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestError {
    Url(UrlError),
    NotHttps,
    OriginChange,
    RedirectLimit,
    NoAddresses,
    LiteralMismatch,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Subresource {
    Style,
    Image,
}

/// A destination plan. The caller must separately establish navigation intent,
/// permission to fetch and which policy applies to the response.
#[derive(Clone, Debug)]
pub struct Get {
    url: Url,
    subresource: Option<Subresource>,
    redirects: u8,
}

impl Get {
    pub fn document(url: Url) -> Result<Self, RequestError> {
        if url.origin().port().is_none() {
            return Err(RequestError::NotHttps);
        }
        Ok(Self {
            url,
            subresource: None,
            redirects: 0,
        })
    }

    pub fn url(&self) -> &Url {
        &self.url
    }

    pub(crate) fn redirects(&self) -> u8 {
        self.redirects
    }

    pub fn kind(&self) -> Option<Subresource> {
        self.subresource
    }

    pub fn subresource(&self, kind: Subresource, reference: &str) -> Result<Self, RequestError> {
        Ok(Self {
            url: self.same_origin(reference)?,
            subresource: Some(kind),
            redirects: 0,
        })
    }

    pub fn redirect(&self, location: &str) -> Result<Self, RequestError> {
        // The hop count belongs to this fetch. Crossing the limit must stop
        // planning before a resolver or a connection can observe another URL.
        if self.redirects >= 5 {
            return Err(RequestError::RedirectLimit);
        }
        Ok(Self {
            url: self.same_origin(location)?,
            subresource: self.subresource,
            redirects: self.redirects + 1,
        })
    }

    fn same_origin(&self, reference: &str) -> Result<Url, RequestError> {
        let url = self.url.join(reference).map_err(RequestError::Url)?;
        if url.origin() != self.url.origin() {
            return Err(RequestError::OriginChange);
        }
        Ok(url)
    }

    /// Supply the complete answer set for this hop, or an empty slice for a literal.
    pub fn pin(self, answers: &[IpAddr]) -> Result<PinnedGet, RequestError> {
        let origin = self.url.origin();
        let port = origin.port().ok_or(RequestError::NotHttps)?;
        let host = origin.host().trim_matches(['[', ']']);
        // INVARIANT: Never select a peer from a mixed public/private set.
        // Literals were already checked during parsing and cannot be redirected
        // to a different address by a supplied answer.
        for &answer in answers {
            check_public(answer).map_err(RequestError::Url)?;
        }
        let ip = if let Ok(literal) = host.parse::<IpAddr>() {
            if answers.iter().any(|&answer| answer != literal) {
                return Err(RequestError::LiteralMismatch);
            }
            literal
        } else {
            *answers.first().ok_or(RequestError::NoAddresses)?
        };
        Ok(PinnedGet {
            request: self,
            peer: SocketAddr::new(ip, port),
        })
    }
}

#[derive(Debug)]
pub struct PinnedGet {
    request: Get,
    peer: SocketAddr,
}

impl PinnedGet {
    pub fn request(&self) -> &Get {
        &self.request
    }

    /// A future connector must use this numeric endpoint without resolving again.
    pub fn peer(&self) -> SocketAddr {
        self.peer
    }

    pub fn serialize(&self) -> Vec<u8> {
        // No caller-supplied headers or body. The validated target omits the
        // fragment and the authority retains the original HTTPS identity.
        let url = self.request.url();
        format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n",
            url.request_target(),
            url.origin().authority()
        )
        .into_bytes()
    }
}
