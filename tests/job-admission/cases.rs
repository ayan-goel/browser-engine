//! Compare actual native list lengths to the timer count without draining
//! a failed runtime. All inputs are compiled here and run under the supervisor.
use super::{Failure, Vm};

fn sample(source: &str, timers: u32, jobs: u32, refused: bool) -> Result<(), Failure> {
    let vm = Vm::new()?;
    vm.eval("const ready = Promise.resolve(); async function step() { await ready; }")?;
    vm.deadline
        .set(super::TaskDeadline::new(std::time::Instant::now()));
    vm.context.with(|ctx| {
        let _ = ctx.eval::<(), _>(source);
        ctx.catch();
        assert_eq!(ctx.be_timer_count(), timers);
        assert_eq!(ctx.be_list_length(), jobs);
        assert_eq!(ctx.be_job_count(), jobs);
        assert_eq!(ctx.be_refused(), refused);
    });
    if refused {
        // Neither resetting a deadline nor catching a JS exception restores
        // capacity after the first refusal. A new VM owns a fresh queue.
        assert!(matches!(
            vm.eval("throw Error()"),
            Err(Failure::Jobs | Failure::Timers)
        ));
        // Even a direct dispatch below the normal Rust task path must
        // refuse without unlinking or running the first pending job.
        assert!(vm.step().is_err());
        vm.context.with(|ctx| {
            assert_eq!(ctx.be_list_length(), jobs);
            assert_eq!(ctx.be_job_count(), jobs);
            assert!(!ctx.be_resize_timers(0));
            ctx.catch();
        });
    }
    Ok(())
}

// These two sources reach the native guard while both older counters still
// have room. A refused enqueue whose C caller ignores the result must also
// stop the script and invalidate the task.
fn stopped(vm: &Vm, source: &str, expected: Failure) -> Result<(), Failure> {
    vm.eval("var passed = false, ran = false; const ready = Promise.resolve(); async function step() { await ready; }")?;
    let result = vm.eval(source);
    assert!(
        matches!(result, Err(reason) if reason as u8 == expected as u8),
        "expected {expected:?}, got {result:?}"
    );
    vm.context.with(|ctx| {
        for flag in ["passed", "ran"] {
            assert!(!ctx.globals().get::<_, bool>(flag).unwrap(), "{flag}");
        }
        assert!(ctx.be_job_count() <= 1000);
        assert_eq!(ctx.be_list_length(), ctx.be_job_count());
    });
    Ok(())
}

fn ignored_refusals() -> Result<(), Failure> {
    let vm = Vm::new()?;
    // Species results create no observed promise, while await skips the JS
    // counter. Only their sum exceeds the queue. Two poll intervals follow.
    stopped(
        &vm,
        "const plain = Promise.resolve();
        plain.constructor = { [Symbol.species]: function(run) { run(() => {}, () => {}); } };
        for (let i=0; i<600; i++) plain.then(() => {});
        for (let i=0; i<600; i++) step();
        for (let i=0; i<20000; i++);
        passed = true;",
        Failure::Jobs,
    )?;
    // Pages no longer have the stack hooks. Open this one VM unsealed, since
    // a CallSite exposes the counter's wrapper. Repeated calls forge room in
    // the JS counter, so the native ceiling must hold without it.
    let vm = Vm::build(false, false)?;
    stopped(
        &vm,
        "const plain = Promise.resolve();
        plain.constructor = { [Symbol.species]: function(run) { run(() => {}, () => {}); } };
        let refund = null;
        plain.then(() => {
            if (refund) return;
            Error.prepareStackTrace = (_, sites) => sites[1].getFunction();
            refund = Error().stack;
            for (let i=0; i<1000; i++) refund();
            for (let i=0; i<1500; i++) plain.then(() => {});
            for (let i=0; i<20000; i++);
            passed = true;
        });",
        Failure::Jobs,
    )?;
    // Fill most of the heap across tasks. Zeroing it in the measured task
    // could reach the clock first on a busy host and hide the heap refusal.
    let vm = Vm::new()?;
    vm.eval("const large = []")?;
    for _ in 0..8 {
        vm.eval("large.push(new ArrayBuffer(8250000))")?;
    }
    // Fulfillment ignores an allocation failure for its reaction. Freeing
    // the heap afterward must not turn the lost reaction into success.
    stopped(
        &vm,
        "let settle, i = 0, list = null;
        const slots = Array(1000).fill(0);
        new Promise(resolve => { settle = resolve; }).then(() => { ran = true; });
        try { for (;;) list = { list }; } catch {}
        // Strings are smaller than a queue entry and close the last gap.
        try { for (; i<1000; i++) slots[i] = 'x' + i; } catch {}
        settle();
        list = null;
        for (let i=0; i<20000; i++);
        passed = true;",
        Failure::Heap,
    )
}

pub fn run() -> Result<(), Failure> {
    ignored_refusals()?;
    for count in [998, 999, 1000] {
        let source = format!("setTimeout(() => {{}}); for (let i=0; i<{count}; ++i) step()");
        sample(&source, 1, count.min(999), count > 999)?;
    }
    sample(
        "Array(5000).fill({then(){}}).map(Promise.resolve,Promise)",
        0,
        1000,
        true,
    )?;
    sample(
        "try { for(let i=0;i<1001;i++) step() } catch {}",
        0,
        1000,
        true,
    )?;
    sample(
        "let id = setInterval(() => {}); clearTimeout(id); for(let i=0;i<1000;i++) step()",
        0,
        1000,
        false,
    )?;
    let occupied = Vm::new()?;
    occupied.context.with(|ctx| {
        // Exercise the native guard directly. The JS registration counter
        // would otherwise reject this combination before the VM sees it.
        ctx.eval::<(), _>("Promise.resolve().then(() => {})")
            .unwrap();
        assert_eq!(ctx.be_list_length(), 1);
        assert!(ctx.be_resize_timers(999));
        assert!(!ctx.be_resize_timers(1000));
        assert_eq!(ctx.be_timer_count(), 999);
        assert!(ctx.be_refused());
    });
    assert!(matches!(occupied.tick(), Err(Failure::Jobs)));
    let vm = Vm::new()?;
    // A dispatched continuation returns its own slot before calling JS.
    vm.eval("let done = 0; queueMicrotask(() => { for(let i=0;i<999;i++) queueMicrotask(() => done++); })")?;
    vm.eval("if (done !== 999) throw Error()")?;
    vm.context.with(|ctx| {
        assert_eq!(ctx.be_job_count(), 0);
        assert_eq!(ctx.be_list_length(), 0);
        assert!(!ctx.be_refused());
    });
    Ok(())
}
