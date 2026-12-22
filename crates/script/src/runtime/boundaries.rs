use super::{Failure, TaskDeadline, Vm};
use rquickjs::Function;
use std::time::{Duration, Instant};

pub fn task_time() -> Result<(), Failure> {
    // Sample the actual policy with supplied instants. Wall-clock sleeps
    // cannot distinguish equality from a scheduler delay at this boundary.
    let start = Instant::now();
    let deadline = TaskDeadline::new(start);
    let edge = start + Duration::from_millis(100);
    assert!(!deadline.expired(edge - Duration::from_nanos(1)));
    assert!(deadline.expired(edge));
    assert!(deadline.expired(edge + Duration::from_nanos(1)));

    // Model a heap scan crossing the deadline after an unnamed exception.
    // No code may resume, and an already expired task must skip the scan.
    let vm = Vm::new()?;
    let expired = TaskDeadline(Instant::now());
    vm.deadline.set(expired);
    let late = vm.task_result::<()>(Err(None), || panic!("late diagnosis"));
    assert!(matches!(late, Err(Failure::Deadline)));
    let success = vm.task_result(Ok(()), || panic!("unexpected diagnosis"));
    assert!(matches!(success, Err(Failure::Deadline)));

    vm.deadline.set(TaskDeadline::new(Instant::now()));
    let failed = vm.task_result::<()>(Err(None), || {
        vm.deadline.set(expired);
        Failure::Heap
    });
    assert!(matches!(failed, Err(Failure::Heap)));
    assert!(matches!(vm.check(), Err(Failure::Deadline)));
    Ok(())
}

pub fn heap_below() -> Result<(), Failure> {
    let vm = Vm::new()?;
    // Leave space for the VM itself. Keep the allocation rooted so reported
    // usage has to include its backing storage after the task returns.
    vm.eval("globalThis.buffer = new ArrayBuffer(63 * 1024 * 1024)")?;
    let usage = vm.runtime.memory_usage();
    assert_eq!(usage.malloc_limit, 64 * 1024 * 1024);
    assert!(usage.malloc_size >= 63 * 1024 * 1024);
    assert!(usage.malloc_size <= usage.malloc_limit);
    Ok(())
}

pub fn stack_edges() -> Result<(), Failure> {
    let vm = Vm::new()?;
    vm.eval("function probe(n) { return n === 0 ? 0 : 1 + probe(n - 1); }")?;

    // Build flags and the target ABI affect frame sizes. Bracket a real
    // refusal in this worker, then replay adjacent depths at the same call
    // site. Never infer bytes per frame or change the configured stack.
    let mut pass = 32;
    let mut fail = 8192;
    assert!(fits(&vm, pass)?);
    assert!(!fits(&vm, fail)?);
    while fail - pass > 1 {
        let depth = pass + (fail - pass) / 2;
        if fits(&vm, depth)? {
            pass = depth;
        } else {
            fail = depth;
        }
    }
    assert!(fits(&vm, pass - 1)?);
    assert!(fits(&vm, pass)?);
    assert!(!fits(&vm, fail)?);
    assert!(!fits(&vm, fail + 1)?);
    Ok(())
}

// Keep the native frame shape identical across search and replay.
#[inline(never)]
fn fits(vm: &Vm, depth: u32) -> Result<bool, Failure> {
    match vm.task(|ctx| {
        let probe: Function = ctx.globals().get("probe")?;
        probe.call::<_, u32>((depth,))
    }) {
        Ok(result) if result == depth => Ok(true),
        Ok(_) => Err(Failure::Script),
        Err(Failure::Stack) => Ok(false),
        Err(error) => Err(error),
    }
}
