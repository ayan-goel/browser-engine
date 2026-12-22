//! Development-only probes. No path accepts script source or document bytes.
#![forbid(unsafe_code)]

mod admission;
mod budgets;
mod dom;
mod navigation;
mod offline;
mod page;
#[cfg(all(target_os = "macos", feature = "sandbox-test"))]
mod probe;
mod requests;
mod runtime;

use runtime::{Failure, Vm};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    #[cfg(all(target_os = "macos", feature = "sandbox-test"))]
    if let [flag, root, port] = &args[..]
        && flag == "--probe"
    {
        return probe::check(root, port);
    }
    let [case] = &args[..] else {
        return ExitCode::from(2);
    };
    match exercise(case) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => ExitCode::from(reason as u8),
    }
}

fn exercise(case: &str) -> Result<(), Failure> {
    match case {
        // A deliberate native stall verifies the supervisor independently
        // of QuickJS and the interrupt callback.
        "stall" => {
            std::thread::sleep(std::time::Duration::from_secs(10));
            Ok(())
        }
        "task-time" => runtime::boundaries::task_time(),
        "heap-below" => runtime::boundaries::heap_below(),
        "stack-edges" => runtime::boundaries::stack_edges(),
        "interaction" => page::interaction(),
        "mdn-prevent-default" => page::mdn::check(),
        "mdn-delegation" => page::delegation::check(),
        "navigate" => page::navigate(),
        "timer-control" => navigation::timer(false),
        "active-timer" => navigation::timer(true),
        "replacement" => navigation::replacement(),
        "forms" => requests::forms(false),
        "form-mismatch" => requests::forms(true),
        "form-reopen" => requests::reopen(),
        "form-bounds" => requests::bounds(),
        "form-lines" => requests::lines(),
        "fetch" => requests::fetch(),
        "denied" => requests::denied(),
        _ => script(case),
    }
}

fn script(case: &str) -> Result<(), Failure> {
    let source = match case {
        "loop" => "for (;;) {}",
        "microtask-loop" => "Promise.resolve().then(() => { for (;;) {} });",
        "stack" => "function recur() { return 1 + recur(); } recur();",
        "heap-minus-one" => "new ArrayBuffer(64 * 1024 * 1024 - 1);",
        "heap" => "new ArrayBuffer(64 * 1024 * 1024);",
        "heap-over" => "new ArrayBuffer(64 * 1024 * 1024 + 1);",
        "jobs" => "for (let i=0; i<1001; ++i) Promise.resolve().then(() => {});",
        "chained" => "function again(){ Promise.resolve().then(again); } again();",
        "timers" => "for (let i=0; i<1001; ++i) setTimeout(() => {}, 1);",
        "reschedule" => "function again() { setTimeout(again); } again();",
        "mixed" => "for (let i=0; i<1000; ++i) setTimeout(() => {}, 1); queueMicrotask(() => {});",
        "timers-below" => "for (let i=0; i<999; ++i) setTimeout(() => {}, 0);",
        "timers-at" => "for (let i=0; i<1000; ++i) setTimeout(() => {}, 0);",
        "below" => "for (let i=0; i<999; ++i) queueMicrotask(() => {});",
        "at" => "for (let i=0; i<1000; ++i) Promise.resolve().then(() => {});",
        "no-io" => {
            r#"
            for (const key of ["os","std","process","require","fetch","load","print",
                             "readFile","XMLHttpRequest","WebSocket","Worker","Deno"]) {
                if (key in globalThis) throw Error(key);
            }
            globalThis.blocked = false;
            import("std").catch(() => { blocked = true; });
        "#
        }
        "recovered" => "globalThis.ready = false; setTimeout(() => { ready = true; }, 1);",
        _ => return budgets::check(case),
    };
    let vm = Vm::new()?;
    vm.eval(source)?;
    vm.drain_timers()?;
    match case {
        "no-io" => vm.eval("if (!blocked) throw Error();"),
        "recovered" => vm.eval("if (!ready) throw Error();"),
        _ => Ok(()),
    }
}
