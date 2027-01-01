use std::net::{IpAddr, SocketAddr};

use crate::{Url, UrlError, address::check_public, dns::is_literal};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestError {
    Url(UrlError),
    NotHttps,
    BlockedPort,
    LiteralHost,
    OriginChange,
    RedirectLimit,
    NoAddresses,
    LiteralMismatch,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Subresource {
    Style,
    Image,
    /// A script that the page's own markup or a module statement names.
    Script,
    /// A script that a running script asks for. Only from the page's site.
    Code,
    /// Data that a running script asks for. Only from the page's site.
    Data,
}

/// A destination plan. The caller must separately establish navigation intent,
/// permission to fetch and which policy applies to the response.
#[derive(Clone, Debug)]
pub struct Get {
    url: Url,
    subresource: Option<Subresource>,
    redirects: u8,
    reach: Reach,
}

/// Which destinations the parts and redirects of one plan may name. Fixed by
/// the first document, so a page can never widen it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reach {
    /// The synthetic peer. Every URL stays on the first origin.
    Fixture,
    /// Any public HTTPS name. Each hop is resolved, pinned and
    /// authenticated on its own (ADR 318).
    Web,
}

// Fetch §2.9 also covers HTTPS. Decide before queueing so even DNS
// cannot observe a rejected destination. Same-origin redirects and
// resources preserve the admitted effective port by construction.
fn blocked_port(port: u16) -> bool {
    matches!(port,
        0 | 1 | 7 | 9 | 11 | 13 | 15 | 17 | 19..=23 | 25 | 37 | 42 | 43 | 53 | 69 | 77 |
        79 | 87 | 95 | 101..=104 | 109..=111 | 113 | 115 | 117 | 119 | 123 | 135 |
        137 | 139 | 143 | 161 | 179 | 389 | 427 | 465 | 512..=515 | 526 | 530..=532 |
        540 | 548 | 554 | 556 | 563 | 587 | 601 | 636 | 989 | 990 | 993 | 995 |
        1719 | 1720 | 1723 | 2049 | 3659 | 4045 | 4190 | 5060 | 5061 | 6000 |
        6566 | 6665..=6669 | 6679 | 6697 | 10080
    )
}

impl Get {
    pub fn document(url: Url) -> Result<Self, RequestError> {
        let port = url.origin().port().ok_or(RequestError::NotHttps)?;
        if blocked_port(port) {
            return Err(RequestError::BlockedPort);
        }
        Ok(Self {
            url,
            subresource: None,
            redirects: 0,
            reach: Reach::Fixture,
        })
    }

    /// Public loads need a DNS name. The TLS profile authenticates names
    /// only, so refuse a numeric host before any lookup or connection.
    pub fn public_document(url: Url) -> Result<Self, RequestError> {
        let get = Self::document(url)?;
        if is_literal(get.url.origin().host()) {
            return Err(RequestError::LiteralHost);
        }
        Ok(Self {
            reach: Reach::Web,
            ..get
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
            url: self.resolve(reference)?,
            subresource: Some(kind),
            redirects: 0,
            reach: self.reach,
        })
    }

    pub fn redirect(&self, location: &str) -> Result<Self, RequestError> {
        // The hop count belongs to this fetch. Crossing the limit must stop
        // planning before a resolver or a connection can observe another URL.
        if self.redirects >= 5 {
            return Err(RequestError::RedirectLimit);
        }
        Ok(Self {
            url: self.resolve(location)?,
            subresource: self.subresource,
            redirects: self.redirects + 1,
            reach: self.reach,
        })
    }

    fn resolve(&self, reference: &str) -> Result<Url, RequestError> {
        if self.reach == Reach::Web {
            // INVARIANT: The same admission as an address the person typed.
            // Never send in the clear, to a private name or to a bare number.
            let url = self.url.join_web(reference).map_err(RequestError::Url)?;
            return Ok(Self::public_document(url)?.url);
        }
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
        self.fields("close")
    }

    /// The same request, asking the server to leave the connection open.
    pub fn serialize_open(&self) -> Vec<u8> {
        self.fields("keep-alive")
    }

    fn fields(&self, connection: &str) -> Vec<u8> {
        // No caller-supplied headers or body. The validated target omits the
        // fragment and the authority retains the original HTTPS identity.
        let url = self.request.url();
        let (target, host) = (url.request_target(), url.origin().authority());
        let extra = match self.request.reach {
            Reach::Fixture => "Accept-Encoding: identity\r\n".into(),
            Reach::Web => self.request.public_fields(),
        };
        format!("GET {target} HTTP/1.1\r\nHost: {host}\r\n{extra}Connection: {connection}\r\n\r\n")
            .into_bytes()
    }
}

impl Get {
    /// The same for every person and page. INVARIANT: no Referer, cookie or
    /// device detail, so a request says only which file is wanted. Servers
    /// commonly refuse a client that names neither itself nor a language.
    fn public_fields(&self) -> String {
        let accept = match self.subresource {
            None => "text/html,application/xhtml+xml,text/plain;q=0.8,*/*;q=0.5",
            Some(Subresource::Style) => "text/css,*/*;q=0.1",
            Some(Subresource::Image) => {
                "image/webp,image/svg+xml,image/png,image/*;q=0.8,*/*;q=0.5"
            }
            Some(Subresource::Script | Subresource::Code) => "*/*",
            Some(Subresource::Data) => "application/json,text/plain,*/*;q=0.5",
        };
        format!(
            "User-Agent: Mozilla/5.0 (Macintosh; arm64) BrowserEngine/0.1\r\nAccept: {accept}\r\n\
             Accept-Language: en-US,en;q=0.9\r\nAccept-Encoding: gzip, deflate\r\n"
        )
    }
}
