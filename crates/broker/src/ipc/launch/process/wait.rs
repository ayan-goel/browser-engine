use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

pub(super) struct Report {
    pub status: ExitStatus,
    pub usage: Option<(u64, u64)>,
}

pub(super) fn poll(pid: libc::pid_t, started: bool) -> io::Result<Option<Report>> {
    let mut raw = 0;
    // SAFETY: rusage contains numeric counters and timevals. Zeroes are
    // valid and leave a missing peak detectable if the OS omits usage.
    let mut counters: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: The owner supplies its exclusive positive child PID. Both
    // outputs are writable and remain private until wait4 matches that PID.
    let result = unsafe { libc::wait4(pid, &mut raw, libc::WNOHANG, &mut counters) };
    if !matched(pid, result)? {
        return Ok(None);
    }
    Ok(Some(Report {
        status: ExitStatus::from_raw(raw),
        // A child killed while held may never have been charged any time.
        usage: if started {
            usage(&counters)
        } else {
            sample(&counters)
        },
    }))
}

pub(super) fn matched(pid: libc::pid_t, result: libc::pid_t) -> io::Result<bool> {
    match result {
        0 => Ok(false),
        n if n == pid => Ok(true),
        -1 => Err(io::Error::last_os_error()),
        // A foreign result cannot prove ownership. Disarm exactly as
        // for ECHILD instead of consulting an unrelated stale errno.
        _ => Err(io::Error::from_raw_os_error(libc::ECHILD)),
    }
}

pub(super) fn usage(raw: &libc::rusage) -> Option<(u64, u64)> {
    // A sub-resolution sample cannot establish a positive measurement.
    sample(raw).filter(|(cpu, peak)| *cpu > 0 && *peak > 0)
}

fn sample(raw: &libc::rusage) -> Option<(u64, u64)> {
    let cpu = micros(raw.ru_utime)?.checked_add(micros(raw.ru_stime)?)?;
    let peak = u64::try_from(raw.ru_maxrss).ok()?;
    // Darwin reports bytes. Linux reports KiB, including for wait4.
    #[cfg(target_os = "linux")]
    let peak = peak.checked_mul(1024)?;
    Some((cpu, peak))
}

fn micros(time: libc::timeval) -> Option<u64> {
    let seconds = u64::try_from(time.tv_sec).ok()?;
    let fraction = u64::try_from(time.tv_usec).ok()?;
    if fraction >= 1_000_000 {
        return None;
    }
    seconds.checked_mul(1_000_000)?.checked_add(fraction)
}
