//! The parent keeps two pipe ends and exclusive wait rights to one child.
mod pipe;
mod process;

pub(super) use pipe::{nonblocking, silent, wait_ready};
pub use process::Confirm;
pub(crate) use process::Process;

use super::wire::Id;
use std::ffi::CString;
use std::io::{self, PipeReader, PipeWriter};
use std::mem::MaybeUninit;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::ptr::null_mut;

// Parallel tests can transiently inherit even CLOEXEC ends between fork
// and exec. Isolate the test that measures immediate EOF from that window.
#[cfg(test)]
pub(super) static PIPE_OBSERVATION: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub(super) struct Child {
    pub input: PipeWriter,
    pub output: PipeReader,
    pub process: Process,
}

/// A held child is suspended before its first instruction. It gets only its
/// two pipes, null stderr and the numbers of its document until confirmed.
pub(super) fn spawn(executable: &Path, id: Id, held: bool) -> io::Result<Child> {
    launch(executable, id, held, c"--child")
}

pub(super) fn maintenance(executable: &Path, id: Id) -> io::Result<Child> {
    launch(executable, id, true, c"--security")
}

fn launch(
    executable: &Path,
    id: Id,
    held: bool,
    mode: &'static std::ffi::CStr,
) -> io::Result<Child> {
    #[cfg(test)]
    let _guard = PIPE_OBSERVATION.lock().unwrap();
    if held && !process::owns_wait() {
        return Err(io::ErrorKind::Unsupported.into());
    }
    let path = CString::new(executable.as_os_str().as_encoded_bytes())?;
    let tab = CString::new(id.tab.to_string())?;
    let document = CString::new(id.document.to_string())?;
    let argv = [
        path.as_ptr().cast_mut(),
        mode.as_ptr().cast_mut(),
        tab.as_ptr().cast_mut(),
        document.as_ptr().cast_mut(),
        null_mut(),
    ];
    let (reader, input) = io::pipe()?;
    let (output, writer) = io::pipe()?;
    nonblocking(&input)?;
    nonblocking(&output)?;
    // Refuse aliasing a standard stream if the parent started with a gap.
    // Otherwise an early dup2 could overwrite the next action's source.
    if reader.as_raw_fd() <= 2 || writer.as_raw_fd() <= 2 {
        return Err(io::ErrorKind::InvalidInput.into());
    }

    let mut attrs = MaybeUninit::zeroed();
    let mut actions = MaybeUninit::zeroed();
    let mut pid = 0;
    // SAFETY: Guards own initialized objects in place through spawn. The
    // terminated vectors and all borrowed C strings and pipe ends stay
    // live for this synchronous call. POSIX does not modify argv or envp.
    unsafe {
        check(libc::posix_spawnattr_init(attrs.as_mut_ptr()))?;
        let attrs = Attributes(attrs.assume_init_mut());
        configure(attrs.0, held)?;
        check(libc::posix_spawn_file_actions_init(actions.as_mut_ptr()))?;
        let actions = Actions(actions.assume_init_mut());
        check(libc::posix_spawn_file_actions_adddup2(
            actions.0,
            reader.as_raw_fd(),
            0,
        ))?;
        check(libc::posix_spawn_file_actions_adddup2(
            actions.0,
            writer.as_raw_fd(),
            1,
        ))?;
        check(libc::posix_spawn_file_actions_addopen(
            actions.0,
            2,
            c"/dev/null".as_ptr(),
            libc::O_WRONLY,
            0,
        ))?;
        check(libc::posix_spawn_file_actions_addchdir_np(
            actions.0,
            c"/".as_ptr(),
        ))?;
        // INVARIANT: macOS closes all unlisted descriptors by default.
        // The Linux fixture runner closes the range after mapping stdio.
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        check(libc::posix_spawn_file_actions_addclosefrom_np(actions.0, 3))?;
        check(libc::posix_spawn(
            &mut pid,
            path.as_ptr(),
            actions.0,
            attrs.0,
            argv.as_ptr(),
            [null_mut()].as_ptr(),
        ))?;
    }
    #[cfg(feature = "launch-counts")]
    super::counts::start();
    Ok(Child {
        input,
        output,
        process: if held {
            Process::held(pid)
        } else {
            Process::new(pid)
        },
    })
}

fn configure(attrs: &mut libc::posix_spawnattr_t, held: bool) -> io::Result<()> {
    #[cfg(not(any(target_os = "macos", all(target_os = "linux", target_env = "gnu"))))]
    return Err(io::ErrorKind::Unsupported.into());

    let flags = libc::POSIX_SPAWN_SETSIGDEF;
    #[cfg(target_os = "macos")]
    let flags = flags
        | libc::POSIX_SPAWN_CLOEXEC_DEFAULT
        | if held {
            // INVARIANT: A held child leads its own process group. If this
            // parent dies, the kernel hangs up that orphaned group. The
            // child would otherwise stay suspended for good.
            libc::POSIX_SPAWN_START_SUSPENDED
                | libc::POSIX_SPAWN_SETPGROUP
                | libc::POSIX_SPAWN_SETSIGMASK
        } else {
            0
        };
    // Linux has no suspended spawn and no signed images. Its test runner
    // still checks the order and every refusal, never the hold itself.
    let mut signals = MaybeUninit::uninit();
    // SAFETY: sigemptyset initializes this local set before use. Match
    // Rust's SIGPIPE reset while preserving the inherited signal mask.
    unsafe {
        if libc::sigemptyset(signals.as_mut_ptr()) != 0
            || libc::sigaddset(signals.as_mut_ptr(), libc::SIGPIPE) != 0
        {
            return Err(io::Error::last_os_error());
        }
        if held && libc::sigaddset(signals.as_mut_ptr(), libc::SIGHUP) != 0 {
            return Err(io::Error::last_os_error());
        }
        check(libc::posix_spawnattr_setsigdefault(attrs, signals.as_ptr()))?;
        if held {
            // A blocked hangup could not end the child before it runs.
            if libc::sigemptyset(signals.as_mut_ptr()) != 0 {
                return Err(io::Error::last_os_error());
            }
            check(libc::posix_spawnattr_setsigmask(attrs, signals.as_ptr()))?;
            check(libc::posix_spawnattr_setpgroup(attrs, 0))?;
        }
        check(libc::posix_spawnattr_setflags(attrs, flags as _))
    }
}

fn check(code: libc::c_int) -> io::Result<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code))
    }
}

struct Attributes<'a>(&'a mut libc::posix_spawnattr_t);

impl Drop for Attributes<'_> {
    fn drop(&mut self) {
        // SAFETY: Created only after successful init and destroyed once.
        unsafe { libc::posix_spawnattr_destroy(self.0) };
    }
}

struct Actions<'a>(&'a mut libc::posix_spawn_file_actions_t);

impl Drop for Actions<'_> {
    fn drop(&mut self) {
        // SAFETY: Created only after successful init and destroyed once.
        unsafe { libc::posix_spawn_file_actions_destroy(self.0) };
    }
}
