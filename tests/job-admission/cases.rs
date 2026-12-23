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
        assert!(vm.runtime.execute_pending_job().is_err());
        vm.context.with(|ctx| {
            assert_eq!(ctx.be_list_length(), jobs);
            assert_eq!(ctx.be_job_count(), jobs);
            assert!(!ctx.be_resize_timers(0));
            ctx.catch();
        });
    }
    Ok(())
}

pub fn run() -> Result<(), Failure> {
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
