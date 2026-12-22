//! The four dns_sd.h calls this process needs. libSystem already exports
//! them, so no library is added. The sandbox refuses the service's socket
//! without the network client entitlement.
use super::family::Family;
use crate::sockets::poll::{self, Interest};
use std::ffi::{CString, c_char, c_void};
use std::io::{self, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::os::fd::BorrowedFd;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::null_mut;
use std::time::{Duration, Instant};

const IPV4: u32 = 0x1;
const IPV6: u32 = 0x2;

// MoreComing only describes what has already reached this process. Wait
// briefly for the rest of a set that the service wrote in two pieces.
const QUIET: Duration = Duration::from_millis(10);

pub(super) enum Scope {
    /// The user's configuration, including VPN and encrypted DNS.
    System,
    /// Records held on this machine. The service sends nothing for these.
    #[cfg(test)]
    LocalOnly,
}

type Reply = extern "C" fn(
    *mut c_void,
    u32,
    u32,
    i32,
    *const c_char,
    *const libc::sockaddr,
    u32,
    *mut c_void,
);

unsafe extern "C" {
    fn DNSServiceGetAddrInfo(
        service: *mut *mut c_void,
        flags: u32,
        interface: u32,
        protocol: u32,
        host: *const c_char,
        reply: Reply,
        context: *mut c_void,
    ) -> i32;
    fn DNSServiceRefSockFD(service: *mut c_void) -> i32;
    fn DNSServiceProcessResult(service: *mut c_void) -> i32;
    fn DNSServiceRefDeallocate(service: *mut c_void);
}

struct Request(*mut c_void);

impl Drop for Request {
    fn drop(&mut self) {
        // SAFETY: Created once by a successful call and released once here.
        // Afterwards the service cannot invoke the callback again.
        unsafe { DNSServiceRefDeallocate(self.0) };
    }
}

pub(super) fn addresses(
    host: &str,
    scope: Scope,
    wait: Duration,
    stopped: &dyn Fn() -> bool,
) -> io::Result<Vec<IpAddr>> {
    // A final dot keeps the user's search domains out of the lookup.
    let name = CString::new(format!("{host}."))?;
    let interface = match scope {
        Scope::System => 0,
        #[cfg(test)]
        Scope::LocalOnly => u32::MAX,
    };
    let start = Instant::now();
    let mut all = Vec::new();
    // Keep A before AAAA, as the paired message parser does.
    for protocol in [IPV4, IPV6] {
        let left = wait.saturating_sub(start.elapsed());
        all.extend(family(&name, interface, protocol, left, stopped)?);
    }
    if all.is_empty() {
        return Err(ErrorKind::NotFound.into());
    }
    Ok(all)
}

struct Context {
    family: Family,
    ipv6: bool,
}

fn family(
    name: &CString,
    interface: u32,
    protocol: u32,
    wait: Duration,
    stopped: &dyn Fn() -> bool,
) -> io::Result<Vec<IpAddr>> {
    let start = Instant::now();
    let mut context = Context {
        family: Family::default(),
        ipv6: protocol == IPV6,
    };
    // Every access during the request goes through this one pointer, so the
    // callback's exclusive borrow never overlaps another.
    let shared = &raw mut context;
    let mut raw = null_mut();
    // SAFETY: The name is copied during the call. context outlives request,
    // which is declared after it and therefore dropped first. The callback
    // only runs inside DNSServiceProcessResult on this thread.
    accept(unsafe {
        DNSServiceGetAddrInfo(
            &mut raw,
            0,
            interface,
            protocol,
            name.as_ptr(),
            receive,
            shared.cast(),
        )
    })?;
    let request = Request(raw);
    // SAFETY: The reference is live. It owns the descriptor and keeps it
    // open until it is released, after the last use of this borrow.
    let socket = unsafe {
        let fd = DNSServiceRefSockFD(request.0);
        if fd < 0 {
            return Err(ErrorKind::NotConnected.into());
        }
        BorrowedFd::borrow_raw(fd)
    };
    loop {
        // SAFETY: No callback is running, so nothing else borrows context.
        let settled = unsafe { (&(*shared).family).settled() };
        let left = wait.saturating_sub(start.elapsed());
        let limit = if settled { left.min(QUIET) } else { left };
        match poll::wait(&socket, Interest::Read, limit, stopped) {
            Err(error) if settled && error.kind() == ErrorKind::TimedOut => break,
            result => result?,
        }
        // SAFETY: The descriptor is readable, so this handles one message
        // without waiting for the service.
        accept(unsafe { DNSServiceProcessResult(request.0) })?;
    }
    drop(request);
    context.family.finish()
}

// Never forward the numeric code. It can describe the user's network.
fn accept(code: i32) -> io::Result<()> {
    if code == 0 {
        return Ok(());
    }
    Err(ErrorKind::NotConnected.into())
}

extern "C" fn receive(
    _service: *mut c_void,
    flags: u32,
    _interface: u32,
    error: i32,
    _host: *const c_char,
    address: *const libc::sockaddr,
    _ttl: u32,
    context: *mut c_void,
) {
    // A panic must not unwind into C. The lookup then times out unanswered.
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: context is the live Context passed at creation, and the
        // caller holds no reference to it while messages are processed.
        let context = unsafe { &mut *context.cast::<Context>() };
        // INVARIANT: The address is undefined whenever error is nonzero.
        let address = if error == 0 {
            // SAFETY: On success the service passes a complete address of
            // the family it names, valid for this callback.
            unsafe { decode(address) }
        } else {
            None
        };
        context.family.event(flags, error, address, context.ipv6);
    }));
}

unsafe fn decode(address: *const libc::sockaddr) -> Option<IpAddr> {
    if address.is_null() {
        return None;
    }
    // SAFETY: The caller guarantees a complete address. Unaligned reads make
    // no assumption about the service's message buffer.
    unsafe {
        match i32::from((&raw const (*address).sa_family).read_unaligned()) {
            libc::AF_INET => {
                let raw = address.cast::<libc::sockaddr_in>().read_unaligned();
                Some(Ipv4Addr::from(raw.sin_addr.s_addr.to_ne_bytes()).into())
            }
            libc::AF_INET6 => {
                let raw = address.cast::<libc::sockaddr_in6>().read_unaligned();
                Some(Ipv6Addr::from(raw.sin6_addr.s6_addr).into())
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The service answers localhost from this machine's own records. The
    // LocalOnly scope guarantees that neither case can produce traffic.
    #[test]
    fn the_real_service_returns_both_local_families() {
        let wait = Duration::from_secs(5);
        let found = addresses("localhost", Scope::LocalOnly, wait, &|| false).unwrap();
        assert!(found.contains(&Ipv4Addr::LOCALHOST.into()));
        assert!(found.contains(&Ipv6Addr::LOCALHOST.into()));
        // The pin that follows a lookup would refuse every one of these.
        assert!(!found.iter().any(|&ip| resources::permits_peer(ip)));
    }

    #[test]
    fn a_stop_interrupts_a_lookup_before_it_answers() {
        let start = Instant::now();
        let name = "no-record.browser-engine.invalid";
        let wait = Duration::from_secs(5);
        let error = addresses(name, Scope::LocalOnly, wait, &|| true).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Interrupted);
        assert!(start.elapsed() < Duration::from_secs(1));
    }
}
