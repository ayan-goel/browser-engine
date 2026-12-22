//! Report where the VM limits act, in bytes, time and queued jobs.
use super::{Failure, Vm};
use rquickjs::{Ctx, Function, prelude::Func};
use std::cell::Cell;
use std::io::Write;
use std::rc::Rc;
use std::time::{Duration, Instant};

// Eleven tasks fit the supervisor's two-second process deadline.
const RUNS: usize = 11;

/// Write one fixed record of integers. It has no page text, and the
/// supervisor rejects any other length.
fn write(record: &[u64]) -> Result<(), Failure> {
    let bytes: Vec<u8> = record.iter().flat_map(|n| n.to_le_bytes()).collect();
    let mut output = std::io::stdout().lock();
    output.write_all(&bytes).map_err(|_| Failure::Script)?;
    output.flush().map_err(|_| Failure::Script)
}

pub fn bounds() -> Result<(), Failure> {
    let mut record = Vec::new();
    record.extend(stack()?);
    record.extend(heap()?);
    for source in [
        "for (let i = 0; i < 1000; i++) queueMicrotask(() => {})",
        "for (let i = 0; i < 1001; i++) queueMicrotask(() => {})",
        "for (let i = 0; i < 1000; i++) resume()",
        "for (let i = 0; i < 1001; i++) resume()",
        "for (let i = 0; i < 100000; i++) resume()",
        // Each native call resolves one thenable without a script frame.
        "Array(100000).fill({ then() {} }).map(Promise.resolve, Promise)",
    ] {
        record.push(queue(source)?);
    }
    write(&record)
}

pub fn latency(source: &str) -> Result<(), Failure> {
    write(&late(source)?)
}

// An address is only used as a number. It is never turned back into a pointer.
#[inline(never)]
fn position() -> usize {
    let marker = 0_u8;
    std::hint::black_box(&marker) as *const u8 as usize
}

/// Bytes from VM creation to the deepest callback at the last accepted
/// depth, plus the size of one recursive step.
fn stack() -> Result<[u64; 2], Failure> {
    let top = position();
    let vm = Vm::new()?;
    let low = Rc::new(Cell::new(usize::MAX));
    let seen = low.clone();
    vm.task(|ctx: Ctx<'_>| {
        ctx.globals().set(
            "mark",
            Func::from(move || seen.set(seen.get().min(position()))),
        )
    })?;
    vm.eval("function dive(n) { mark(); return n === 0 ? 0 : 1 + dive(n - 1); }")?;
    let reach = |depth: u32| -> Result<(bool, usize), Failure> {
        low.set(usize::MAX);
        let result = vm.task(|ctx| {
            let dive: Function = ctx.globals().get("dive")?;
            dive.call::<_, u32>((depth,))
        });
        match result {
            Ok(_) => Ok((true, top - low.get())),
            Err(Failure::Stack) => Ok((false, top - low.get())),
            Err(error) => Err(error),
        }
    };
    let (mut pass, mut fail) = (32, 8192);
    while fail - pass > 1 {
        let depth = pass + (fail - pass) / 2;
        if reach(depth)?.0 {
            pass = depth;
        } else {
            fail = depth;
        }
    }
    let (accepted, used) = reach(pass)?;
    if !accepted || reach(fail)?.0 {
        return Err(Failure::Script);
    }
    let step = used - reach(pass - 1)?.1;
    Ok([used as u64, step as u64])
}

// Every object is rooted and points only to its predecessor. Cycle
// collection cannot free this list. Defer those full scans to teardown
// only for the two fixed heap probes, keeping the real allocator limit.
fn object_probe() -> Result<Vm, Failure> {
    let vm = Vm::new()?;
    vm.runtime.set_gc_threshold(usize::MAX);
    vm.eval(
        "var list = null; function fill() { for (let i = 0; i < 2000; i++) list = { list }; }",
    )?;
    Ok(vm)
}

pub fn heap_objects() -> Result<(), Failure> {
    let vm = object_probe()?;
    // Keep the original two million attempted objects. Smaller callbacks
    // give the task deadline room to act independently of heap pressure.
    vm.eval("for (let i = 0; i < 1000; i++) setTimeout(fill);")?;
    match vm.drain_timers() {
        Err(Failure::Heap) => {
            verify_full(&vm)?;
            Err(Failure::Heap)
        }
        outcome => outcome,
    }
}

fn verify_full(vm: &Vm) -> Result<u64, Failure> {
    let used = vm.runtime.memory_usage().malloc_size as usize;
    if used > super::HEAP || super::HEAP - used >= 1 << 20 {
        return Err(Failure::Mismatch);
    }
    Ok(used as u64)
}

/// Live bytes before the probe, the largest accepted single buffer, then
/// live bytes when small rooted objects first exhaust the heap.
fn heap() -> Result<[u64; 3], Failure> {
    let vm = Vm::new()?;
    vm.eval("function hold(n) { new ArrayBuffer(n); }")?;
    let live = vm.runtime.memory_usage().malloc_size as u64;
    let fits = |bytes: u32| match vm.task(|ctx| {
        let hold: Function = ctx.globals().get("hold")?;
        hold.call::<_, ()>((bytes,))
    }) {
        Ok(()) => Ok(true),
        Err(Failure::Heap) => Ok(false),
        Err(error) => Err(error),
    };
    let (mut pass, mut fail) = (63 << 20, 64 << 20);
    while fail - pass > 1 {
        let bytes = pass + (fail - pass) / 2;
        if fits(bytes)? {
            pass = bytes;
        } else {
            fail = bytes;
        }
    }
    if !fits(pass)? || fits(fail)? {
        return Err(Failure::Script);
    }
    let vm = object_probe()?;
    for _ in 0..1000 {
        // Walking the growing graph after every batch made the measurement
        // quadratic. The list remains rooted even after allocation fails.
        match vm.eval("fill()") {
            Ok(()) => (),
            Err(Failure::Heap) => return Ok([live, u64::from(pass), verify_full(&vm)?]),
            Err(error) => return Err(error),
        }
    }
    Err(Failure::Script)
}

/// Microseconds from the 100 ms deadline to control returning to Rust.
/// Report the median and the maximum. One late sample is a real delay for
/// the person waiting, so the median alone would hide it.
fn late(source: &str) -> Result<[u64; 2], Failure> {
    let mut late = [0; RUNS];
    for sample in &mut late {
        let vm = Vm::new()?;
        let start = Instant::now();
        if !matches!(vm.eval(source), Err(Failure::Deadline)) {
            return Err(Failure::Script);
        }
        let over = start.elapsed().saturating_sub(Duration::from_millis(100));
        *sample = over.as_micros() as u64;
    }
    late.sort_unstable();
    Ok([late[RUNS / 2], late[RUNS - 1]])
}

/// Entries actually present in the VM queue when a task ends, before any
/// checkpoint. Count by removing them, since the VM exposes no length.
fn queue(source: &str) -> Result<u64, Failure> {
    let vm = Vm::new()?;
    vm.eval("const ready = Promise.resolve(); async function resume() { await ready; }")?;
    vm.deadline.set(super::TaskDeadline::new(Instant::now()));
    vm.context.with(|ctx| {
        let _ = ctx.eval::<(), _>(source);
        ctx.catch();
    });
    let mut count = 0;
    while vm.runtime.is_job_pending() {
        // A stopped VM can fail the job. The entry has still left the queue.
        let _ = vm.runtime.execute_pending_job();
        count += 1;
    }
    Ok(count)
}
