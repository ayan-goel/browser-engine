//! Only the reply reader is required to outlive the worker. The request
//! writer closes before script execution to delimit the one-shot body.
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};

#[allow(unsafe_code)]
fn parent() -> libc::pid_t {
    // SAFETY: getppid has no preconditions. The number is used only for
    // comparison, never to identify an authorized sender or signal a peer.
    unsafe { libc::getppid() }
}

#[allow(unsafe_code)]
fn present(expected: libc::pid_t, current: libc::pid_t, reply: BorrowedFd<'_>) -> bool {
    // A worker adopted by the init process has already lost its owner.
    if expected <= 1 || current != expected {
        return false;
    }
    let mut stream = libc::pollfd {
        fd: reply.as_raw_fd(),
        events: libc::POLLOUT,
        revents: 0,
    };
    // SAFETY: poll borrows one initialized record and a live pipe end.
    // A full pipe is still connected. Only failure or a terminal event
    // ends the operation before its existing wall deadline.
    let result = unsafe { libc::poll(&mut stream, 1, 0) };
    result >= 0 && stream.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) == 0
}

pub fn watcher() -> impl Fn() -> bool {
    let original = parent();
    let reply = std::io::stdout();
    move || present(original, parent(), reply.as_fd())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::pipe;

    #[test]
    fn an_open_reply_reader_cannot_substitute_for_the_original_parent() {
        let (_input, reply) = pipe().unwrap();
        for (original, current) in [(0, 0), (1, 1), (10, 1), (10, 11), (-1, -1)] {
            assert!(!present(original, current, reply.as_fd()));
        }
    }

    #[test]
    fn request_eof_is_normal_but_reply_reader_loss_is_terminal() {
        let (_request, sender) = pipe().unwrap();
        let (reader, reply) = pipe().unwrap();
        assert!(present(10, 10, reply.as_fd()));
        drop(sender);
        assert!(present(10, 10, reply.as_fd()));
        drop(reader);
        assert!(!present(10, 10, reply.as_fd()));
    }
}
