//! Names resolve through mDNSResponder, the service every Mac app uses.
//! ADR 093 explains why this process never sends DNS packets itself.
use std::io;
use std::net::IpAddr;
use std::time::Duration;

#[cfg(any(test, target_os = "macos"))]
mod family;
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod service;

#[cfg(target_os = "macos")]
pub(super) fn system(
    host: &str,
    wait: Duration,
    stopped: &dyn Fn() -> bool,
) -> io::Result<Vec<IpAddr>> {
    service::addresses(host, service::Scope::System, wait, stopped)
}

// Only the Mac target has a reviewed resolver. Refuse elsewhere rather than
// falling back to a resolver file that can bypass the user's settings.
#[cfg(not(target_os = "macos"))]
pub(super) fn system(
    _host: &str,
    _wait: Duration,
    _stopped: &dyn Fn() -> bool,
) -> io::Result<Vec<IpAddr>> {
    Err(io::ErrorKind::Unsupported.into())
}
