//! Darwin limits apply to the disposable process, never the trusted driver.
#![allow(unsafe_code)]

pub(super) fn install() -> bool {
    // Pipes carry all legitimate output. Forbid growing even a new file
    // in the shared sandbox container. Empty names can still persist.
    let limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: The initialized structure outlives this synchronous system call.
    unsafe { libc::setrlimit(libc::RLIMIT_FSIZE, &limit) == 0 }
}
