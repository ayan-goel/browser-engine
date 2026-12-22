use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Code(i32),
    Killed,
}

pub fn run(worker: &Path, args: &[&str]) -> Outcome {
    let mut child = Command::new(worker)
        .args(args)
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // The outer deadline includes process startup and native work where
    // the VM interrupt may never fire. Always reap before replacing a worker.
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return Outcome::Code(status.code().expect("unexpected worker crash"));
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            assert!(!child.wait().unwrap().success());
            return Outcome::Killed;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub fn exercise(worker: &Path) {
    use Outcome::*;
    for (case, expected) in [
        ("stall", Killed),
        ("unknown", Code(2)),
        ("loop", Code(10)),
        ("microtask-loop", Code(10)),
        ("stack", Code(11)),
        ("heap", Code(12)),
        ("jobs", Code(13)),
        ("chained", Code(13)),
        ("timers", Code(14)),
        ("reschedule", Code(14)),
        ("mixed", Code(13)),
        ("timers-below", Code(0)),
        ("timers-at", Code(0)),
        ("below", Code(0)),
        ("at", Code(0)),
        ("no-io", Code(0)),
        ("recovered", Code(0)),
        ("interaction", Code(0)),
        ("navigate", Code(0)),
        ("forms", Code(0)),
        ("form-bounds", Code(0)),
        ("fetch", Code(0)),
        ("denied", Code(0)),
    ] {
        assert_eq!(run(worker, &[case]), expected, "{case}");
        println!("{case} passed");
    }
}
