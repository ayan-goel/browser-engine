//! Task handling for a picked document. Limits stay terminal, while an
//! ordinary script error is counted so one bad script cannot blank a page.
use super::{Failure, TaskDeadline, Vm, named};
use crate::admission::JOBS;
use rquickjs::Ctx;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

impl Vm {
    /// Count rejections that no handler claims by the end of a turn.
    pub fn track_rejections(&self) -> Rc<Cell<u32>> {
        let pending = Rc::new(Cell::new(0_u32));
        let count = pending.clone();
        self.runtime
            .set_host_promise_rejection_tracker(Some(Box::new(move |_, _, _, handled| {
                count.set(if handled {
                    count.get().saturating_sub(1)
                } else {
                    count.get().saturating_add(1)
                });
            })));
        pending
    }

    /// Run one task and all of its jobs. None means that the task threw.
    pub fn turn<T>(
        &self,
        action: impl FnOnce(Ctx<'_>) -> rquickjs::Result<T>,
    ) -> Result<Option<T>, Failure> {
        self.deadline.set(TaskDeadline::new(Instant::now()));
        let result = self
            .context
            .with(|ctx| action(ctx.clone()).map_err(|_| named(&ctx)));
        // INVARIANT: check both ledgers before treating a throw as harmless.
        // A script can catch a refusal and then throw something ordinary.
        self.within_limits()?;
        let value = match result {
            Ok(value) => Some(value),
            Err(reason) => match reason.unwrap_or_else(|| self.unnamed()) {
                Failure::Script => None,
                limit => return Err(limit),
            },
        };
        for _ in 0..JOBS {
            let job = self.runtime.execute_pending_job();
            self.within_limits()?;
            // Reactions turn a throw into a rejection. A failed job itself
            // means that the VM could not run it, so nothing may continue.
            if !job.map_err(|_| Failure::Script)? {
                return Ok(value);
            }
        }
        if self.runtime.is_job_pending() {
            return Err(Failure::Jobs);
        }
        Ok(value)
    }

    /// Run at most one timer that is due at this elapsed time.
    pub fn fire(&self, clock: u32) -> Result<Option<bool>, Failure> {
        self.turn(|ctx| self.next.clone().restore(&ctx)?.call((clock,)))
    }

    /// Move the clock forward and return the wait for the next timer.
    pub fn wait(&self, clock: u32) -> Result<Option<u32>, Failure> {
        self.deadline.set(TaskDeadline::new(Instant::now()));
        let delay: f64 = self
            .context
            .with(|ctx| self.next.clone().restore(&ctx)?.call((clock, true)))
            .map_err(|_| Failure::Script)?;
        self.within_limits()?;
        // The maximum value on the wire means that no timer is pending.
        Ok((delay >= 0.).then_some(delay.min(f64::from(u32::MAX - 1)) as u32))
    }

    fn within_limits(&self) -> Result<(), Failure> {
        self.check()?;
        self.context
            .with(|ctx| match (ctx.be_refused(), ctx.be_heap_refused()) {
                (false, _) => Ok(()),
                (true, true) => Err(Failure::Heap),
                (true, false) => Err(Failure::Jobs),
            })
    }
}
