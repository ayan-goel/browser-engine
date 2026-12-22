use std::io;
use std::net::{SocketAddr, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

/// Begin one nonblocking connection. The standard library can only connect
/// inside a single blocking wait, which a stop request could not interrupt.
pub(super) fn start(peer: SocketAddr) -> io::Result<TcpStream> {
    let family = match peer {
        SocketAddr::V4(_) => libc::AF_INET,
        SocketAddr::V6(_) => libc::AF_INET6,
    };
    // SAFETY: socket takes no pointers. A nonnegative result is a new
    // descriptor that nothing else owns, so OwnedFd may close it.
    let socket = unsafe {
        let fd = libc::socket(family, libc::SOCK_STREAM, 0);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        OwnedFd::from_raw_fd(fd)
    };
    let fd = socket.as_raw_fd();
    // Darwin has no atomic flag for this. The child never spawns a process,
    // so no fork can observe the descriptor before it is marked.
    // SAFETY: Integer fcntl operations on our own live descriptor.
    check(unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) })?;
    let socket = TcpStream::from(socket);
    socket.set_nonblocking(true)?;
    // A peer that closed early must produce an error, never a fatal signal.
    #[cfg(target_os = "macos")]
    {
        let on: libc::c_int = 1;
        // SAFETY: The option reads one live c_int of the stated size.
        check(unsafe {
            libc::setsockopt(
                fd,
                libc::SOL_SOCKET,
                libc::SO_NOSIGPIPE,
                (&raw const on).cast(),
                size_of::<libc::c_int>() as _,
            )
        })?;
    }
    let started = match peer {
        SocketAddr::V4(peer) => {
            let raw = libc::sockaddr_in {
                #[cfg(target_os = "macos")]
                sin_len: size_of::<libc::sockaddr_in>() as _,
                sin_family: family as _,
                sin_port: peer.port().to_be(),
                sin_addr: libc::in_addr {
                    s_addr: u32::from_ne_bytes(peer.ip().octets()),
                },
                sin_zero: [0; 8],
            };
            // SAFETY: raw is a complete address of the stated size and
            // outlives this call, which copies it.
            unsafe { libc::connect(fd, (&raw const raw).cast(), size_of_val(&raw) as _) }
        }
        SocketAddr::V6(peer) => {
            let raw = libc::sockaddr_in6 {
                #[cfg(target_os = "macos")]
                sin6_len: size_of::<libc::sockaddr_in6>() as _,
                sin6_family: family as _,
                sin6_port: peer.port().to_be(),
                sin6_flowinfo: peer.flowinfo(),
                sin6_addr: libc::in6_addr {
                    s6_addr: peer.ip().octets(),
                },
                sin6_scope_id: peer.scope_id(),
            };
            // SAFETY: As above for the IPv6 form.
            unsafe { libc::connect(fd, (&raw const raw).cast(), size_of_val(&raw) as _) }
        }
    };
    match check(started) {
        Err(error) if error.raw_os_error() != Some(libc::EINPROGRESS) => Err(error),
        _ => Ok(socket),
    }
}

fn check(result: libc::c_int) -> io::Result<()> {
    if result < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
