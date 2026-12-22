//! Darwin exposes task RSS to the parent without a task port or extra rights.
use crate::Error;
use std::mem::MaybeUninit;
use std::process::Child;

pub(super) const MAX_BYTES: u64 = 256 << 20;

#[allow(unsafe_code)]
fn sample(child: &Child) -> std::io::Result<u64> {
    let mut info = MaybeUninit::<libc::proc_taskinfo>::uninit();
    let len = size_of::<libc::proc_taskinfo>() as libc::c_int;
    // SAFETY: The buffer matches PROC_PIDTASKINFO in size and alignment.
    // Only a full synchronous write initializes it. The supervisor owns the
    // unreaped child throughout the call, preventing PID reuse.
    unsafe {
        let count = libc::proc_pidinfo(
            child.id() as libc::pid_t,
            libc::PROC_PIDTASKINFO,
            0,
            info.as_mut_ptr().cast(),
            len,
        );
        if count <= 0 {
            return Err(std::io::Error::last_os_error());
        }
        if count != len {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(info.assume_init().pti_resident_size)
    }
}

pub(super) fn check(child: &Child, ceiling: u64) -> Result<(), Error> {
    validate(sample(child), ceiling)
}

fn validate(result: std::io::Result<u64>, ceiling: u64) -> Result<(), Error> {
    match result {
        Ok(bytes) if bytes > ceiling => Err(Error::Limit),
        Ok(_) => Ok(()),
        // Darwin may retire the task before waitpid reports its status.
        // Only ESRCH permits waiting for that status under the same deadline.
        Err(e) if e.raw_os_error() == Some(libc::ESRCH) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

#[test]
fn resident_threshold_includes_the_last_byte() {
    assert_eq!(validate(Ok(MAX_BYTES - 1), MAX_BYTES), Ok(()));
    assert_eq!(validate(Ok(MAX_BYTES), MAX_BYTES), Ok(()));
    assert_eq!(validate(Ok(MAX_BYTES + 1), MAX_BYTES), Err(Error::Limit));
}

#[test]
fn only_a_retired_task_may_lack_a_sample() {
    let failure = |code| validate(Err(std::io::Error::from_raw_os_error(code)), MAX_BYTES);
    assert_eq!(failure(libc::ESRCH), Ok(()));
    assert_eq!(
        failure(libc::EPERM),
        Err(Error::Io(std::io::ErrorKind::PermissionDenied))
    );
}
