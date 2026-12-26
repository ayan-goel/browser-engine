use crate::admission::{Admission, JOBS};
use rquickjs::{Context, Ctx, Function, Persistent, Runtime, context::intrinsic};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

#[cfg(not(feature = "reserved-vm"))]
pub mod boundaries;
#[cfg(feature = "reserved-vm")]
mod local;
#[cfg(not(feature = "reserved-vm"))]
pub mod measure;
mod step;
#[cfg(not(feature = "reserved-vm"))]
pub mod timer_turns;

const HEAP: usize = 64 * 1024 * 1024;
// The VM checks its stack on entry to a script frame. A native callback below
// that check is not counted, so hold back 16 KiB to keep the whole task within
// the 512 KiB ceiling of S03.
const STACK: usize = (512 - 16) * 1024;

#[derive(Clone, Copy)]
struct TaskDeadline(Instant);

impl TaskDeadline {
    fn new(start: Instant) -> Self {
        Self(start + Duration::from_millis(100))
    }

    fn expired(self, now: Instant) -> bool {
        now >= self.0
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Failure {
    Unknown = 2,
    Script = 3,
    Deadline = 10,
    Stack,
    Heap,
    Jobs,
    Timers,
    Mismatch,
    #[cfg(feature = "reserved-vm")]
    Document = 18,
    #[cfg(feature = "reserved-vm")]
    Sandbox = 20,
}

/// Classify a thrown value, or None where the VM left no message.
fn named(ctx: &Ctx<'_>) -> Option<Failure> {
    let error = ctx.catch();
    match error.as_exception().and_then(|e| e.message()).as_deref() {
        Some("Maximum call stack size exceeded") => Some(Failure::Stack),
        Some("out of memory") => Some(Failure::Heap),
        Some(_) => Some(Failure::Script),
        None => None,
    }
}

pub struct Vm {
    // Drop retained callbacks before releasing their context and runtime.
    next: Persistent<Function<'static>>,
    context: Context,
    runtime: Runtime,
    deadline: Rc<Cell<TaskDeadline>>,
    admission: Rc<Admission>,
}

impl Vm {
    pub fn new() -> Result<Self, Failure> {
        Self::build(false, true)
    }

    pub fn for_page() -> Result<Self, Failure> {
        Self::build(true, true)
    }

    /// Only the queue study opens a VM unsealed. It needs the stack hooks to
    /// prove that the native ceiling holds without the JS counter.
    fn build(page: bool, sealed: bool) -> Result<Self, Failure> {
        let runtime = Runtime::new().map_err(|_| Failure::Script)?;
        runtime.set_memory_limit(HEAP);
        runtime.set_max_stack_size(STACK);
        type Builtins = (
            intrinsic::Eval,
            intrinsic::MapSet,
            intrinsic::TypedArrays,
            intrinsic::Promise,
        );
        // Only the compiled DOM bootstrap needs Proxy. It captures and removes
        // the constructor before evaluating any page source.
        let context = if page {
            Context::custom::<(Builtins, intrinsic::Proxy)>(&runtime)
        } else {
            Context::custom::<Builtins>(&runtime)
        }
        .map_err(|_| Failure::Script)?;
        let admission = Rc::new(Admission::default());
        admission.observe(&runtime);
        let next = context
            .with(|ctx| {
                let next = admission.install(ctx.clone())?;
                if sealed {
                    ctx.eval::<(), _>(include_str!("runtime/seal.js"))?;
                }
                Ok::<_, rquickjs::Error>(next)
            })
            .map_err(|_| Failure::Script)?;
        // Bootstrap only the fixed host API under the process watchdog.
        // Arm the per-task clock after setup so startup cannot consume it.
        let deadline = Rc::new(Cell::new(TaskDeadline(Instant::now())));
        let clock = deadline.clone();
        // The promise hook cannot veto an internal enqueue. Stop at the
        // next interrupt poll or the task boundary, before draining more jobs.
        let guard = admission.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || {
            guard.failure().is_some() || clock.get().expired(Instant::now())
        })));
        Ok(Self {
            next,
            context,
            runtime,
            deadline,
            admission,
        })
    }

    pub fn eval(&self, source: &str) -> Result<(), Failure> {
        self.task(|ctx| ctx.eval(source))
    }

    pub fn drain_timers(&self) -> Result<(), Failure> {
        while self.tick()? {}
        Ok(())
    }

    pub fn tick(&self) -> Result<bool, Failure> {
        self.task(|ctx| self.next.clone().restore(&ctx)?.call(()))
    }

    pub fn task<T>(
        &self,
        action: impl FnOnce(Ctx<'_>) -> rquickjs::Result<T>,
    ) -> Result<T, Failure> {
        // INVARIANT: all promise reactions share the initiating task's deadline.
        // Check again on return because short jobs can miss the interrupt poll.
        self.deadline.set(TaskDeadline::new(Instant::now()));
        let result = self
            .context
            .with(|ctx| action(ctx.clone()).map_err(|_| named(&ctx)));
        let value = self.task_result(result, || self.unnamed())?;
        for _ in 0..JOBS {
            let job = self.step();
            self.check()?;
            if !job? {
                return Ok(value);
            }
        }
        if self.runtime.is_job_pending() {
            return Err(Failure::Jobs);
        }
        Ok(value)
    }

    /// A failed job is terminal. Reactions turn an ordinary throw into a
    /// rejection, so only the VM itself can fail one.
    fn step(&self) -> Result<bool, Failure> {
        self.context
            .with(|ctx| step::step(&ctx))
            .map_err(|()| Failure::Script)
    }

    fn task_result<T>(
        &self,
        result: Result<T, Option<Failure>>,
        diagnose: impl FnOnce() -> Failure,
    ) -> Result<T, Failure> {
        // Check every callback before any diagnostic work. QuickJS walks
        // the entire heap for an unnamed failure. That native scan can only
        // classify an error, and the process watchdog still bounds it.
        self.check()?;
        result.map_err(|reason| reason.unwrap_or_else(diagnose))
    }

    fn unnamed(&self) -> Failure {
        // Small objects can fill the heap so completely that the VM cannot
        // allocate the text of its own error. Only a nearly full heap may
        // explain a missing message. A script can also throw a bare null.
        let usage = self.runtime.memory_usage();
        if usage.malloc_limit - usage.malloc_size < 1024 * 1024 {
            Failure::Heap
        } else {
            Failure::Script
        }
    }

    fn check(&self) -> Result<(), Failure> {
        if self.deadline.get().expired(Instant::now()) {
            return Err(Failure::Deadline);
        }
        self.admission.failure().map_or(Ok(()), Err)
    }
}
