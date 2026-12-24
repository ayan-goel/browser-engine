//! Notice when a watched child stops being the process that was confirmed.
use std::os::fd::OwnedFd;

pub(super) struct Watch {
    #[cfg_attr(not(target_os = "macos"), expect(dead_code))]
    queue: OwnedFd,
    seen: u32,
}

#[cfg(target_os = "macos")]
mod darwin {
    use super::Watch;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::ptr::{null, null_mut};

    const CHANGED: u32 = libc::NOTE_EXEC | libc::NOTE_FORK;

    impl Watch {
        pub fn arm(pid: libc::pid_t) -> Option<Self> {
            // SAFETY: A nonnegative result is a new descriptor we own. The
            // single change entry is initialized and read synchronously.
            unsafe {
                let raw = libc::kqueue();
                if raw < 0 {
                    return None;
                }
                let queue = OwnedFd::from_raw_fd(raw);
                let mut change: libc::kevent = std::mem::zeroed();
                change.ident = pid as _;
                change.filter = libc::EVFILT_PROC;
                change.flags = libc::EV_ADD;
                change.fflags = CHANGED | libc::NOTE_EXIT;
                // An exited child cannot be registered and is refused here.
                (libc::kevent(raw, &change, 1, null_mut(), 0, null()) == 0)
                    .then_some(Self { queue, seen: 0 })
            }
        }

        fn poll(&mut self) -> u32 {
            let zero = libc::timespec {
                tv_sec: 0,
                tv_nsec: 0,
            };
            // SAFETY: One writable event and a zero timeout. The kernel
            // clears reported flags, so keep every one of them here.
            unsafe {
                let mut event: libc::kevent = std::mem::zeroed();
                match libc::kevent(self.queue.as_raw_fd(), null(), 0, &mut event, 1, &zero) {
                    0 => {}
                    1 if event.flags & libc::EV_ERROR == 0 => self.seen |= event.fflags,
                    // A failed query cannot show that nothing happened.
                    _ => self.seen = u32::MAX,
                }
            }
            self.seen
        }

        pub fn still(&mut self) -> bool {
            self.poll() == 0
        }

        pub fn same_image(&mut self) -> bool {
            self.poll() & CHANGED == 0
        }
    }
}

// Linux runs the unsigned test children only. It has no equivalent notice
// and nothing there may count as evidence for the signed launch.
#[cfg(not(target_os = "macos"))]
impl Watch {
    pub fn arm(_: libc::pid_t) -> Option<Self> {
        Some(Self {
            queue: std::fs::File::open("/dev/null").ok()?.into(),
            seen: 0,
        })
    }

    pub fn still(&mut self) -> bool {
        self.seen == 0
    }

    pub fn same_image(&mut self) -> bool {
        self.seen == 0
    }
}
