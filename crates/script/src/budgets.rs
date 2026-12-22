use crate::runtime::{Failure, Vm};

pub fn check(case: &str) -> Result<(), Failure> {
    let source = match case {
        "async-below" => "schedule(999)",
        "async-at" => "schedule(1000)",
        "async-mixed" => "setTimeout(() => {}); schedule(1000)",
        "async-timer" => "schedule(1000); setTimeout(() => {})",
        // Running even the first queued job would hit the deadline. Require
        // job exhaustion before the checkpoint executes any of this work.
        "async-over" => "schedule(1001, true)",
        "thenable-over" => {
            "for (let i = 0; i < 1001; i++) Promise.resolve({ then() { for (;;) {} } })"
        }
        "timer-order" => {
            r#"let trace = "";
            const record = marker => () => { trace += marker; };
            const late = setTimeout(record("X"), 9);
            const first = setTimeout(() => {
                trace += "A";
                clearTimeout(first);
                clearTimeout(late);
                clearTimeout(late);
                setTimeout(record("D"), 1);
                setTimeout(record("C"), 0);
                queueMicrotask(record("M"));
            }, 2);
            setTimeout(record("B"), 2);
            setTimeout(() => {
                trace += "E";
                const removed = setTimeout(record("Y"));
                clearTimeout(removed);
                setTimeout(record("F"));
            }, 4);"#
        }
        "slot-reuse" => {
            r#"clearTimeout(setTimeout(() => { throw Error(); }));
            setTimeout(() => schedule(1000));
            schedule(999);"#
        }
        "intrinsics" => {
            r#"function changed() { throw Error(); }
            Array.prototype.splice = Array.prototype.shift = changed;
            Array.prototype.findIndex = Promise.prototype.then = changed;
            Math.max = Number.isSafeInteger = changed;
            clearTimeout(setTimeout(changed));
            setTimeout(() => completed++);
            queueMicrotask(() => completed++);"#
        }
        "rejected" => "for (let i = 0; i < 1001; i++) Promise.reject();",
        "caught" => {
            r#"try {
                for (let i = 0; i < 1001; i++) queueMicrotask(() => {});
            } catch {}
            try { setTimeout(() => {}); } catch {}"#
        }
        _ => return Err(Failure::Unknown),
    };
    let vm = Vm::new()?;
    // Await one already-fulfilled promise so each call creates exactly one
    // result promise and queues a continuation without using our JS then.
    vm.eval(
        r#"
        const ready = Promise.resolve();
        let completed = 0;
        async function resume(stall) {
            await ready;
            if (stall) { for (;;) {} }
            completed++;
        }
        function schedule(n, stall = false) {
            for (let i = 0; i < n; i++) resume(stall);
        }
    "#,
    )?;
    vm.eval(source)?;
    vm.drain_timers()?;
    match case {
        "async-below" => vm.eval("if (completed !== 999) throw Error()"),
        "async-at" => vm.eval("if (completed !== 1000) throw Error()"),
        "timer-order" => vm.eval("if (trace !== 'AMBCDEF') throw Error()"),
        "intrinsics" => vm.eval("if (completed !== 2) throw Error()"),
        "slot-reuse" => vm.eval("if (completed !== 1999) throw Error()"),
        _ => Ok(()),
    }
}
