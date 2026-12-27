//! The synthetic owner launches only fixed programs with private pipes.
use super::Owner;
use std::ffi::CString;
use std::io::{self, PipeReader, PipeWriter};
use std::mem::MaybeUninit;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::ptr::null_mut;

#[path = "pipe_tests.rs"]
mod tests;

fn valid([input, output, errors]: [i32; 3]) -> bool {
    // A mapping onto stdio must never replace a later action's source.
    input > 2 && output > 2 && errors > 2 && input != output && input != errors && output != errors
}

fn check(code: i32) -> io::Result<()> {
    match code {
        0 => Ok(()),
        _ => Err(io::Error::from_raw_os_error(code)),
    }
}

struct Actions<'a>(&'a mut libc::posix_spawn_file_actions_t);
struct Attributes<'a>(&'a mut libc::posix_spawnattr_t);

#[allow(unsafe_code)]
impl Drop for Actions<'_> {
    fn drop(&mut self) {
        // SAFETY: The guard borrows initialized actions exclusively until destruction.
        unsafe { libc::posix_spawn_file_actions_destroy(self.0) };
    }
}

#[allow(unsafe_code)]
impl Drop for Attributes<'_> {
    fn drop(&mut self) {
        // SAFETY: Only a successful initialization creates this guard.
        unsafe { libc::posix_spawnattr_destroy(self.0) };
    }
}

#[allow(unsafe_code)]
fn owns_wait() -> bool {
    // SAFETY: Query only. The initialized structure is private to this call.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        libc::sigaction(libc::SIGCHLD, std::ptr::null(), &mut action) == 0
            && action.sa_sigaction == libc::SIG_DFL
            && action.sa_flags & libc::SA_NOCLDWAIT == 0
    }
}

#[allow(unsafe_code)]
pub(crate) fn launch<const N: usize>(
    path: &Path,
    arguments: [String; N],
) -> io::Result<(Owner, PipeWriter, PipeReader, PipeReader)> {
    if !owns_wait()
        || !cfg!(any(
            target_os = "macos",
            all(target_os = "linux", target_env = "gnu")
        ))
    {
        return Err(io::ErrorKind::Unsupported.into());
    }
    let path = CString::new(path.as_os_str().as_encoded_bytes())?;
    let args = arguments
        .into_iter()
        .map(CString::new)
        .collect::<Result<Vec<_>, _>>()?;
    let mut argv = vec![path.as_ptr().cast_mut()];
    argv.extend(args.iter().map(|arg| arg.as_ptr().cast_mut()));
    argv.push(null_mut());
    let (reader, input) = io::pipe()?;
    let (output, writer) = io::pipe()?;
    let (diagnostics, errors) = io::pipe()?;
    let sources = [reader.as_raw_fd(), writer.as_raw_fd(), errors.as_raw_fd()];
    if !valid(sources) {
        return Err(io::ErrorKind::InvalidInput.into());
    }

    let mut attrs = MaybeUninit::zeroed();
    let mut actions = MaybeUninit::zeroed();
    let mut pid = 0;
    // SAFETY: Both guards are created after successful initialization.
    // The descriptors, terminated argument and environment arrays, and
    // immutable C strings remain live through the synchronous spawn.
    unsafe {
        check(libc::posix_spawnattr_init(attrs.as_mut_ptr()))?;
        let attrs = Attributes(attrs.assume_init_mut());
        check(libc::posix_spawn_file_actions_init(actions.as_mut_ptr()))?;
        let actions = Actions(actions.assume_init_mut());
        for (dest, source) in sources.into_iter().enumerate() {
            check(libc::posix_spawn_file_actions_adddup2(
                actions.0,
                source,
                dest as i32,
            ))?;
        }
        check(libc::posix_spawn_file_actions_addchdir_np(
            actions.0,
            c"/".as_ptr(),
        ))?;
        // INVARIANT: closing on exec must include unrelated descriptors
        // that their original owner deliberately made inheritable.
        #[cfg(target_os = "macos")]
        check(libc::posix_spawnattr_setflags(
            attrs.0,
            libc::POSIX_SPAWN_CLOEXEC_DEFAULT as _,
        ))?;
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
    // Transfer the exclusive wait obligation before any fallible caller work.
    assert!(pid > 0);
    Ok((Owner(Some(pid)), input, output, diagnostics))
}
