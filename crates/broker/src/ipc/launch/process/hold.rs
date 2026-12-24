//! Admission of a child whose image the parent has not confirmed yet.
use super::{Child, Process, Terminal, watch::Watch};

/// Report whether the live process runs the one sealed image. The service
/// supplies this, so no Security framework code enters this crate. The
/// number stays valid for the call because only this owner can reap it.
pub type Confirm = extern "C" fn(pid: i32) -> bool;

// The S03 worker ceilings. The child limits itself as well, but only these
// readings come from the operating system after it is gone.
const CPU_MICROS: u64 = 3_000_000;
const PEAK_BYTES: u64 = 256 << 20;

pub(super) fn within_limits(terminal: &Terminal) -> bool {
    terminal.cpu_micros <= CPU_MICROS && terminal.peak_bytes <= PEAK_BYTES
}

/// Automatic reaping would free a PID while its owner still trusts it.
pub(in crate::ipc::launch) fn owns_wait() -> bool {
    // SAFETY: A null new action only reads the current disposition into
    // this zeroed, exclusively owned structure.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        libc::sigaction(libc::SIGCHLD, std::ptr::null(), &mut action) == 0
            && action.sa_sigaction == libc::SIG_DFL
            && action.sa_flags & libc::SA_NOCLDWAIT == 0
    }
}

impl Process {
    pub(in crate::ipc::launch) fn held(pid: libc::pid_t) -> Self {
        let mut process = Self::new(pid);
        process.limited = true;
        process.started = false;
        process
    }

    /// INVARIANT: The watch precedes the identity check, so an exec, fork
    /// or exit during that check is seen. Check output last. A child that
    /// someone else resumed may already have spoken.
    pub(in crate::ipc) fn confirm(&mut self, confirm: Confirm, silent: impl Fn() -> bool) -> bool {
        let Some(Child::Owned(pid)) = self.child else {
            return false;
        };
        let Some(watch) = Watch::arm(pid) else {
            return false;
        };
        let watch = self.watch.insert(watch);
        !self.started && confirm(pid) && watch.still() && silent()
    }

    pub(in crate::ipc) fn resume(&mut self) -> bool {
        let (Some(Child::Owned(pid)), Some(_), false) = (&self.child, &self.watch, self.started)
        else {
            return false;
        };
        // From here on a missing CPU charge is no longer plausible.
        self.started = true;
        // SAFETY: The unreaped positive PID can name only our own child.
        unsafe { libc::kill(*pid, libc::SIGCONT) == 0 }
    }

    /// Whether a running child is still the process that was confirmed. An
    /// exit is not a change. The pipe and the wait already report it.
    pub(in crate::ipc) fn intact(&mut self) -> bool {
        match &mut self.watch {
            Some(watch) => self.started && watch.same_image(),
            None => !self.limited,
        }
    }
}
