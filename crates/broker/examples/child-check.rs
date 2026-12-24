//! Launch the real network child through the service's own pool on Linux,
//! where it has no resolver and so can reach nothing (ADR 244). macOS runs
//! it only inside the sandboxed trial app.
#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("Run this check on Linux only.");
    ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use broker::ipc::{Error, Terminal};
    use broker::pool::Pool;
    use std::os::unix::process::ExitStatusExt;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicBool;

    extern "C" fn accept(pid: i32) -> bool {
        pid > 0
    }
    extern "C" fn refuse(_: i32) -> bool {
        false
    }
    // Reserved, so it names no host even if a lookup were possible.
    const PAGE: &str = "https://browser-engine-check.invalid/";

    let Some(path) = std::env::args().nth(1).map(PathBuf::from) else {
        return ExitCode::FAILURE;
    };
    let stop = AtomicBool::new(false);
    let ended = |terminal: Option<Terminal>| {
        // The slot returns only with this child's own status and usage.
        let terminal = terminal.expect("a final status");
        assert!(terminal.cpu_micros > 0 && terminal.peak_bytes > 0);
        terminal.status
    };
    let pool = Pool::confirmed(&path, accept).unwrap();
    let mut tab = pool.client(1).unwrap();
    for document in 1..=2 {
        let result = tab.navigate(document, PAGE, &stop);
        assert_eq!(result.err(), Some(Error::Dns));
        // After its answer it either left by itself or lost to the owner.
        let status = ended(tab.terminal(document));
        assert!(status.success() || status.signal() == Some(libc::SIGKILL));
        assert!(!tab.occupied());
    }
    let pool = Pool::confirmed(&path, refuse).unwrap();
    let mut tab = pool.client(1).unwrap();
    assert_eq!(tab.navigate(1, PAGE, &stop).err(), Some(Error::Untrusted));
    assert!(!ended(tab.terminal(1)).success());
    assert_eq!(tab.navigate(2, PAGE, &stop).err(), Some(Error::Untrusted));
    println!("The network child ran under the worker launch, limits and accounting.");
    ExitCode::SUCCESS
}
