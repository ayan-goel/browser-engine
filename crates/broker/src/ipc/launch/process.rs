use std::io;

// Only the launching worker may wait for this process. As with std::process,
// the harness must not auto-reap children or use an independent waiter.
pub(in crate::ipc) struct Process(Option<libc::pid_t>);

impl Process {
    pub(super) fn new(pid: libc::pid_t) -> Self {
        assert!(pid > 0);
        Self(Some(pid))
    }

    #[cfg(test)]
    pub(in crate::ipc) fn adopt(child: std::process::Child) -> Self {
        // The blocking-read fixture uses a separate acknowledgement pipe.
        // Dropping the std handle leaves the wait obligation with us.
        Self::new(child.id() as libc::pid_t)
    }

    #[cfg(test)]
    pub(in crate::ipc) fn reaped(&self) -> bool {
        self.0.is_none()
    }

    pub(in crate::ipc) fn terminate(&mut self) -> io::Result<()> {
        let Some(pid) = self.0 else {
            return Ok(());
        };
        if self.wait(pid, libc::WNOHANG)? {
            return Ok(());
        }
        // SAFETY: A positive, exclusively owned, unreaped PID targets only
        // our child. An exit racing the signal still requires a wait.
        if unsafe { libc::kill(pid, libc::SIGKILL) } != 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(libc::ESRCH) {
                return Err(error);
            }
        }
        self.wait(pid, 0)?;
        Ok(())
    }

    fn wait(&mut self, pid: libc::pid_t, options: libc::c_int) -> io::Result<bool> {
        loop {
            // SAFETY: Only the matching positive PID is eligible. No exit
            // status is requested. Forget it before any repeated cleanup.
            match unsafe { libc::waitpid(pid, std::ptr::null_mut(), options) } {
                0 => return Ok(false),
                n if n == pid => {
                    self.0 = None;
                    return Ok(true);
                }
                _ => {
                    let error = io::Error::last_os_error();
                    if error.kind() != io::ErrorKind::Interrupted {
                        return Err(error);
                    }
                }
            }
        }
    }
}
