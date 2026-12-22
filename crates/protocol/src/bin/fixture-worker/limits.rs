//! Darwin limits apply to the disposable process, never the trusted driver.

pub(super) fn install() -> bool {
    // Pipes carry all legitimate output. Forbid growing even a new file
    // in the shared sandbox container. Empty names can still persist.
    restrict(libc::RLIMIT_FSIZE, 0) && restrict(libc::RLIMIT_CPU, 3)
}

#[allow(unsafe_code)]
fn restrict(resource: libc::c_int, ceiling: libc::rlim_t) -> bool {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: All synchronous calls use an initialized, exclusively owned
    // structure. Discard the result on any error before reading document data.
    unsafe {
        if libc::getrlimit(resource, &mut limit) != 0 {
            return false;
        }
        // Never relax a stricter inherited soft limit, even temporarily.
        let target = limit.rlim_cur.min(ceiling);
        limit.rlim_cur = target;
        limit.rlim_max = target;
        libc::setrlimit(resource, &limit) == 0
            && libc::getrlimit(resource, &mut limit) == 0
            && limit.rlim_cur == target
            && limit.rlim_max == target
    }
}
