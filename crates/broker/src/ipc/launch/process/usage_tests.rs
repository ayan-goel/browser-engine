use super::wait::usage;

fn sample() -> libc::rusage {
    // SAFETY: All fields are integer counters or timevals. Initialize
    // unused counters too so the test never depends on stack contents.
    let mut raw: libc::rusage = unsafe { std::mem::zeroed() };
    raw.ru_utime.tv_sec = 2;
    raw.ru_utime.tv_usec = 999_999;
    raw.ru_stime.tv_usec = 1;
    raw.ru_maxrss = 123;
    raw
}

#[test]
fn adds_both_cpu_clocks_and_normalizes_the_native_peak() {
    let (micros, bytes) = usage(&sample()).unwrap();
    assert_eq!(micros, 3_000_000);
    #[cfg(target_os = "linux")]
    assert_eq!(bytes, 123 * 1024);
    #[cfg(target_os = "macos")]
    assert_eq!(bytes, 123);
}

#[test]
fn rejects_missing_counters_and_invalid_timevals() {
    let mut idle = sample();
    idle.ru_utime.tv_sec = 0;
    idle.ru_utime.tv_usec = 0;
    idle.ru_stime.tv_usec = 0;
    assert_eq!(usage(&idle), None);
    for peak in [0, -1] {
        let mut raw = sample();
        raw.ru_maxrss = peak;
        assert_eq!(usage(&raw), None);
    }
    for micros in [-1, 1_000_000] {
        let mut raw = sample();
        raw.ru_stime.tv_usec = micros;
        assert_eq!(usage(&raw), None);
    }
    let mut raw = sample();
    raw.ru_utime.tv_sec = -1;
    assert_eq!(usage(&raw), None);
}

#[cfg(target_pointer_width = "64")]
#[test]
fn rejects_overflow_within_one_clock_and_across_clocks() {
    let mut raw = sample();
    raw.ru_stime.tv_sec = i64::MAX;
    assert_eq!(usage(&raw), None);
    raw.ru_stime.tv_sec = (u64::MAX / 1_000_000) as i64;
    assert_eq!(usage(&raw), None);
    #[cfg(target_os = "linux")]
    {
        let mut raw = sample();
        raw.ru_maxrss = i64::MAX;
        assert_eq!(usage(&raw), None);
    }
}
