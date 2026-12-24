use std::io;
use std::os::fd::{AsRawFd, BorrowedFd};
use std::time::Instant;

pub(in crate::ipc) fn nonblocking(pipe: &impl AsRawFd) -> io::Result<()> {
    let fd = pipe.as_raw_fd();
    // SAFETY: Both integer fcntl operations use our live parent end.
    // The opposite end has a separate open file description in the child.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFL);
        if flags < 0 || libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) < 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

pub(in crate::ipc) fn wait_ready(
    pipe: BorrowedFd<'_>,
    writing: bool,
    deadline: Instant,
) -> io::Result<()> {
    let mut interest = libc::pollfd {
        fd: pipe.as_raw_fd(),
        events: if writing { libc::POLLOUT } else { libc::POLLIN },
        revents: 0,
    };
    // Round up a partial millisecond to avoid spinning near expiry.
    // The owner rechecks the deadline after every wake, at most 5 ms apart
    // under normal scheduling. Hangup becomes EOF or EPIPE on transfer.
    let remaining = deadline.saturating_duration_since(Instant::now());
    let millis = remaining.as_nanos().div_ceil(1_000_000).min(5);
    // SAFETY: poll borrows exactly one initialized entry with a live fd.
    if unsafe { libc::poll(&mut interest, 1, millis as _) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// True while the peer has written nothing and still holds its end open.
/// Looks without reading. A failed query cannot show silence.
pub(in crate::ipc) fn silent(pipe: BorrowedFd<'_>) -> bool {
    let mut interest = libc::pollfd {
        fd: pipe.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: poll borrows exactly one initialized entry with a live fd.
    unsafe { libc::poll(&mut interest, 1, 0) == 0 }
}
