use rquickjs::{Context, Ctx, Function, Persistent, Runtime, context::intrinsic};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const JOBS: usize = 1000;

#[derive(Debug, Clone, Copy)]
pub enum Failure {
    Unknown = 2,
    Script = 3,
    Deadline = 10,
    Stack,
    Heap,
    Jobs,
    Timers,
}

pub struct Vm {
    // Drop retained callbacks before releasing their context and runtime.
    next: Persistent<Function<'static>>,
    context: Context,
    runtime: Runtime,
    deadline: Rc<Cell<Instant>>,
    failure: Rc<Cell<Option<Failure>>>,
}

impl Vm {
    pub fn new() -> Result<Self, Failure> {
        let runtime = Runtime::new().map_err(|_| Failure::Script)?;
        runtime.set_memory_limit(64 * 1024 * 1024);
        runtime.set_max_stack_size(512 * 1024);
        let deadline = Rc::new(Cell::new(Instant::now() + Duration::from_millis(100)));
        let clock = deadline.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= clock.get())));
        let context = Context::custom::<(
            intrinsic::Eval,
            intrinsic::MapSet,
            intrinsic::TypedArrays,
            intrinsic::Promise,
        )>(&runtime)
        .map_err(|_| Failure::Script)?;
        let failure = Rc::new(Cell::new(None));
        let rejected = failure.clone();
        let next = context
            .with(|ctx| -> rquickjs::Result<_> {
                let stop = Function::new(ctx.clone(), move |timer: bool| {
                    rejected.set(Some(if timer {
                        Failure::Timers
                    } else {
                        Failure::Jobs
                    }));
                })?;
                let setup: Function = ctx.eval(include_str!("tasks.js"))?;
                let next: Function = setup.call((JOBS, stop))?;
                Ok(Persistent::save(&ctx, next))
            })
            .map_err(|_| Failure::Script)?;
        Ok(Self {
            next,
            context,
            runtime,
            deadline,
            failure,
        })
    }

    pub fn eval(&self, source: &str) -> Result<(), Failure> {
        self.task(|ctx| ctx.eval(source))
    }

    pub fn drain_timers(&self) -> Result<(), Failure> {
        // Reject endlessly rescheduled timers even if each task is short.
        for turn in 0..=JOBS {
            if !self.task(|ctx| {
                self.next
                    .clone()
                    .restore(&ctx)?
                    .call::<_, bool>((turn == JOBS,))
            })? {
                return Ok(());
            }
        }
        Err(Failure::Timers)
    }

    fn task<T>(&self, action: impl FnOnce(Ctx<'_>) -> rquickjs::Result<T>) -> Result<T, Failure> {
        // INVARIANT: all promise reactions share the initiating task's deadline.
        // Check again on return because short jobs can miss the interrupt poll.
        self.deadline
            .set(Instant::now() + Duration::from_millis(100));
        let result = self.context.with(|ctx| {
            action(ctx.clone()).map_err(|_| {
                let error = ctx.catch();
                match error.as_exception().and_then(|e| e.message()).as_deref() {
                    Some("Maximum call stack size exceeded") => Failure::Stack,
                    Some("out of memory") => Failure::Heap,
                    _ => Failure::Script,
                }
            })
        });
        self.check()?;
        let value = result?;
        for _ in 0..JOBS {
            let job = self.runtime.execute_pending_job();
            self.check()?;
            if !job.map_err(|_| Failure::Script)? {
                return Ok(value);
            }
        }
        if self.runtime.is_job_pending() {
            return Err(Failure::Jobs);
        }
        Ok(value)
    }

    fn check(&self) -> Result<(), Failure> {
        if Instant::now() >= self.deadline.get() {
            return Err(Failure::Deadline);
        }
        self.failure.get().map_or(Ok(()), Err)
    }
}
