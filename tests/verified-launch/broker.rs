//! The production pool and the real child under the study's confirmation.
//! Rust reads the pool's own terminal evidence, which the service hides.
use broker::ipc::{Budget, Cleanup, Error, LeaseState, Terminal};
use broker::pool::{Client, Pool};
use resources::Subresource;
use std::cell::Cell;
use std::ffi::{CStr, OsStr, c_char};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

// Keep the packet validator's C symbols in this one archive.
extern crate protocol;

mod load;

const PAGE: &str = "https://fixture.test/color.html";

unsafe extern "C" {
    safe fn study_select(rule: i32, disturbance: i32);
    safe fn study_confirm(pid: i32) -> bool;
    safe fn study_status() -> i32;
}

extern "C" fn confirm(pid: i32) -> bool {
    study_confirm(pid)
}

// Numbers follow Rule and Disturbance in Rules.swift.
const SEALED: i32 = 0;
const FAULTS: i32 = 1;

struct Case(&'static str, &'static str, i32, i32, Option<&'static str>);

const CASES: &[Case] = &[
    Case("complete", "Controlled", SEALED, 0, Some("pattern.png")),
    Case("wrong-hash", "OtherControlled", SEALED, 0, None),
    Case("wrong-identifier", "MisnamedControlled", 2, 0, None),
    Case("wrong-team", "LooseControlled", 3, 0, None),
    Case("adhoc-control", "LooseControlled", 4, 0, None),
    Case("foreign-team", "Controlled", 5, 0, None),
    Case("gone", "Controlled", SEALED, 1, None),
    Case("early-resume", "Controlled", SEALED, 2, None),
    Case("swapped-resume", "FaultyControlled", SEALED, 2, None),
    // Approved, the probe proves its own six denials and then serves. Not
    // approved but woken early, it proves them too and still gets nothing.
    Case("probe-control", "ProbeControlled", 6, 0, None),
    Case("probe-resume", "ProbeControlled", SEALED, 2, None),
    Case(
        "early-exit",
        "FaultyControlled",
        FAULTS,
        0,
        Some("quit.png"),
    ),
    Case("stale", "FaultyControlled", FAULTS, 0, Some("stale.png")),
    Case("resist", "FaultyControlled", FAULTS, 0, Some("held.png")),
    Case("cpu", "FaultyControlled", FAULTS, 0, Some("spin.png")),
    Case("memory", "FaultyControlled", FAULTS, 0, Some("fill.png")),
    Case("recovered", "Controlled", SEALED, 0, Some("pattern.png")),
];

fn word<T>(result: &Result<T, Error>) -> String {
    match result {
        Ok(_) => "ok".into(),
        Err(Error::Cleanup { failure, .. }) => format!(
            "cleanup-{}",
            match failure {
                Cleanup::UnexpectedExit(_) => "exit",
                Cleanup::Excess(_) => "excess",
                Cleanup::InvalidUsage(_) => "unmeasured",
                _ => "lost",
            }
        ),
        Err(Error::Io(_)) => "io".into(),
        Err(error) => format!("{error:?}").to_lowercase(),
    }
}

fn ending(terminal: Option<Terminal>) -> String {
    let Some(end) = terminal else {
        return "none 0 0 0".into();
    };
    let status = match (end.status.code(), end.status.signal()) {
        (Some(code), _) => format!("exit {code}"),
        (_, Some(signal)) => format!("signal {signal}"),
        _ => "none 0".into(),
    };
    format!("{status} {} {}", end.cpu_micros, end.peak_bytes)
}

fn fetch(tab: &mut Client<'_>, document: u64, name: &str) -> Result<(), Error> {
    let stop = AtomicBool::new(false);
    // Stop only once a real prefix has arrived and the child is stuck.
    let held = |partial| match partial && name == "held.png" {
        true => LeaseState::Stopped,
        false => LeaseState::Live,
    };
    let budget = Budget::leased_public(&stop, &held);
    tab.fetch_with(document, Subresource::Image, name, budget)
        .map(drop)
}

fn cases(folder: &Path) {
    for Case(name, tool, rule, disturbance, part) in CASES {
        let pool = Pool::confirmed(&folder.join(tool), confirm).unwrap();
        let mut tab = pool.client(1).unwrap();
        study_select(*rule, *disturbance);
        let page = tab.navigate(1, PAGE, &AtomicBool::new(false));
        let status = study_status();
        let part = part.map_or("none".into(), |part| word(&fetch(&mut tab, 1, part)));
        let closed = word(&tab.close());
        let ending = ending(tab.terminal(1));
        // A fresh tab shows whether admission survived, with no disturbance.
        let mut next = pool.client(2).unwrap();
        study_select(*rule, 0);
        let after = word(&next.navigate(1, PAGE, &AtomicBool::new(false)));
        println!(
            "broker {name} {status} {} {part} {closed} {ending} {after} {}",
            word(&page),
            tab.occupied()
        );
    }
}

fn swap(folder: &Path) {
    let pool = Pool::confirmed(&folder.join("Controlled"), confirm).unwrap();
    // The Swift half checks the file before this call and pauses inside the
    // confirmation, so the harness can change the path on both sides.
    study_select(SEALED, 7);
    let mut tab = pool.client(1).unwrap();
    let page = word(&tab.navigate(1, PAGE, &AtomicBool::new(false)));
    println!(
        "broker swap {} {page} {}",
        study_status(),
        ending(tab.terminal(1))
    );
}

fn orphan(folder: &Path, mode: &str) {
    let busy = mode.ends_with("busy");
    let tool = ["Controlled", "FaultyControlled"][usize::from(busy)];
    let pool = Pool::confirmed(&folder.join(tool), confirm).unwrap();
    study_select(i32::from(busy), if mode.ends_with("held") { 5 } else { 0 });
    let mut tab = pool.client(1).unwrap();
    let stop = AtomicBool::new(false);
    tab.navigate(1, PAGE, &stop).unwrap();
    let said = Cell::new(false);
    let caller = |partial| {
        if partial && !said.replace(true) {
            println!("busy");
        }
        LeaseState::Live
    };
    if busy {
        let budget = Budget::leased_public(&stop, &caller);
        let _ = tab.fetch_with(1, Subresource::Image, "held.png", budget);
    }
    println!("busy");
    loop {
        std::thread::park();
    }
}

fn latency(folder: &Path) {
    let pool = Pool::confirmed(&folder.join("Controlled"), confirm).unwrap();
    study_select(SEALED, 0);
    let mut tab = pool.client(1).unwrap();
    let mut whole = Vec::new();
    for document in 1..=151 {
        let begin = Instant::now();
        tab.navigate(document, PAGE, &AtomicBool::new(false))
            .unwrap();
        tab.close().unwrap();
        // The first launch also maps the tool from disk.
        if document > 1 {
            whole.push(begin.elapsed().as_micros());
        }
    }
    whole.sort_unstable();
    println!(
        "latency broker-whole {} {} {} 150",
        whole[75], whole[142], whole[149]
    );
}

#[unsafe(no_mangle)]
unsafe extern "C" fn broker_study(mode: *const c_char, folder: *const c_char) -> i32 {
    // SAFETY: The Swift caller borrows two terminated strings to this call.
    let (mode, folder) = unsafe { (CStr::from_ptr(mode), CStr::from_ptr(folder)) };
    let folder = Path::new(OsStr::from_bytes(folder.to_bytes()));
    match mode.to_str() {
        Ok("broker") => cases(folder),
        Ok("swap-broker") => swap(folder),
        Ok("storm") => load::run(folder),
        Ok("latency") => latency(folder),
        Ok(mode) if mode.starts_with("orphan-broker-") => orphan(folder, mode),
        _ => return 2,
    }
    0
}

/// Wait for a condition that other threads reach within a few seconds.
fn until(done: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < end, "load did not settle");
        std::thread::sleep(Duration::from_millis(5));
    }
}
