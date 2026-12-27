use super::*;
use std::os::unix::process::ExitStatusExt;

fn receipt(raw: i32, usage: Option<(u64, u64)>) -> wait::Report {
    wait::Report {
        status: ExitStatus::from_raw(raw),
        usage,
    }
}

#[test]
fn usage_requires_both_positive_measurements_even_for_exit_zero() {
    for usage in [None, Some((0, 1)), Some((1, 0)), Some((0, 0))] {
        assert!(accepted(receipt(0, usage)).is_none());
    }
}

#[test]
fn usage_accepts_exact_ceilings_and_rejects_one_unit_more() {
    let cpu = 60_000_000;
    let peak = 256 * 1024 * 1024;
    for usage in [(cpu, peak), (1, 1)] {
        assert!(accepted(receipt(0, Some(usage))).unwrap().success());
    }
    for usage in [
        (cpu + 1, peak),
        (cpu, peak + 1),
        (u64::MAX, 1),
        (1, u64::MAX),
    ] {
        assert!(accepted(receipt(0, Some(usage))).is_none());
    }
}

#[test]
fn usage_keeps_the_actual_failure_status() {
    for raw in [18 << 8, 20 << 8, libc::SIGKILL] {
        let exit = accepted(receipt(raw, Some((1, 1)))).unwrap();
        assert_eq!(exit.into_raw(), raw);
    }
}
