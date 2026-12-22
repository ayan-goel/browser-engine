use std::io::{self, ErrorKind};
use std::os::fd::{AsFd, AsRawFd};
use std::time::{Duration, Instant};

// Bounds the delay between a stop request and the socket closing. Twenty
// wakes a second while a peer stalls costs little beside a page load.
const SLICE: Duration = Duration::from_millis(50);

#[derive(Clone, Copy)]
pub(crate) enum Interest {
    Read,
    Write,
}

/// Return once the descriptor is ready or has failed. The caller learns
/// which from its next operation.
pub(crate) fn wait(
    source: &impl AsFd,
    interest: Interest,
    limit: Duration,
    stopped: &dyn Fn() -> bool,
) -> io::Result<()> {
    let events = match interest {
        Interest::Read => libc::POLLIN,
        Interest::Write => libc::POLLOUT,
    };
    let start = Instant::now();
    loop {
        if stopped() {
            return Err(ErrorKind::Interrupted.into());
        }
        let left = limit.saturating_sub(start.elapsed());
        // Poll once more at zero so readiness at the deadline still counts.
        if poll(source, events, left.min(SLICE))? != 0 {
            return Ok(());
        }
        if left.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
    }
}

/// True once the other end of a pipe has closed. The owner of a network
/// child closes its request pipe to stop work it no longer wants.
pub(crate) fn hung_up(source: &impl AsFd) -> bool {
    let closed = libc::POLLHUP | libc::POLLERR | libc::POLLNVAL;
    // Darwin reports a hangup only when asked for it. Linux always does.
    // An unreadable state also means nobody can receive the result.
    poll(source, libc::POLLHUP, Duration::ZERO).map_or(true, |found| found & closed != 0)
}

fn poll(source: &impl AsFd, events: i16, limit: Duration) -> io::Result<i16> {
    let mut entry = libc::pollfd {
        fd: source.as_fd().as_raw_fd(),
        events,
        revents: 0,
    };
    // Round up a partial millisecond to avoid spinning near the deadline.
    let millis = limit.min(SLICE).as_nanos().div_ceil(1_000_000);
    // SAFETY: poll borrows one initialized entry whose descriptor stays open
    // through this synchronous call.
    if unsafe { libc::poll(&mut entry, 1, millis as _) } < 0 {
        let error = io::Error::last_os_error();
        // A signal is not progress. The caller's loop rechecks its limits.
        if error.kind() != ErrorKind::Interrupted {
            return Err(error);
        }
        return Ok(0);
    }
    Ok(entry.revents)
}
