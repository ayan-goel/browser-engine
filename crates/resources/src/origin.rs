use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::{UrlError, address::check_public};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Origin {
    host: String,
    port: Option<u16>,
}

impl Origin {
    pub(crate) fn parse(scheme: &str, authority: &str) -> Result<Self, UrlError> {
        if !scheme.eq_ignore_ascii_case("fixture") && !scheme.eq_ignore_ascii_case("https") {
            return Err(UrlError::UnsupportedScheme);
        }
        if authority.contains('@') {
            return Err(UrlError::Credentials);
        }
        if scheme.eq_ignore_ascii_case("fixture") {
            if !authority.eq_ignore_ascii_case("reader") {
                return Err(UrlError::InvalidHost);
            }
            return Ok(Self {
                host: "reader".into(),
                port: None,
            });
        }
        let (host, suffix) = if let Some(rest) = authority.strip_prefix('[') {
            let (literal, suffix) = rest.split_once(']').ok_or(UrlError::InvalidHost)?;
            let ip: Ipv6Addr = literal.parse().map_err(|_| UrlError::InvalidHost)?;
            check_public(IpAddr::V6(ip))?;
            (format!("[{ip}]"), suffix)
        } else {
            let (name, suffix) = authority.split_at(authority.find(':').unwrap_or(authority.len()));
            (canonical_host(name)?, suffix)
        };
        let port = if suffix.is_empty() {
            443
        } else {
            suffix
                .strip_prefix(':')
                .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|s| s.parse::<u16>().ok())
                .filter(|&port| port != 0)
                .ok_or(UrlError::InvalidPort)?
        };
        Ok(Self {
            host,
            port: Some(port),
        })
    }

    pub fn scheme(&self) -> &'static str {
        if self.port.is_some() {
            "https"
        } else {
            "fixture"
        }
    }

    /// IPv6 literals include brackets as in an HTTP authority.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// A fixture has no transport port. HTTPS includes the effective default.
    pub fn port(&self) -> Option<u16> {
        self.port
    }

    pub fn authority(&self) -> String {
        match self.port {
            Some(port) if port != 443 => format!("{}:{port}", self.host),
            _ => self.host.clone(),
        }
    }
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}://{}", self.scheme(), self.authority())
    }
}

fn canonical_host(input: &str) -> Result<String, UrlError> {
    if let Ok(ip) = input.parse::<Ipv4Addr>() {
        check_public(IpAddr::V4(ip))?;
        return Ok(ip.to_string());
    }
    let host = input.to_ascii_lowercase();
    // Single-label names can depend on a private search domain. Reject numeric
    // endings so a downstream resolver cannot reinterpret legacy IPv4 spellings.
    let (_, last) = host.rsplit_once('.').ok_or(UrlError::InvalidHost)?;
    if last.bytes().all(|b| b.is_ascii_digit())
        || last
            .strip_prefix("0x")
            .is_some_and(|s| s.bytes().all(|b| b.is_ascii_hexdigit()))
        || host.len() > 253
        || !host.split('.').all(valid_label)
    {
        return Err(UrlError::InvalidHost);
    }
    for local in ["localhost", "local", "home.arpa", "internal", "onion"] {
        if host == local || host.strip_suffix(local).is_some_and(|s| s.ends_with('.')) {
            return Err(UrlError::ForbiddenAddress);
        }
    }
    Ok(host)
}

fn valid_label(label: &str) -> bool {
    (1..=63).contains(&label.len())
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
