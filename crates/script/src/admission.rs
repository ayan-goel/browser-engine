use crate::runtime::Failure;
use rquickjs::{Ctx, Function, Persistent, Runtime, promise::PromiseHookType};
use std::cell::Cell;
use std::rc::Rc;

pub const JOBS: usize = 1000;

#[derive(Default)]
pub struct Admission {
    timers: Cell<usize>,
    unfulfilled: Cell<usize>,
    failure: Cell<Option<Failure>>,
}

impl Admission {
    pub fn failure(&self) -> Option<Failure> {
        self.failure.get()
    }

    fn reject(&self, reason: Failure) {
        // Preserve the first refusal even when JS catches the exception and
        // immediately attempts a different registration.
        if self.failure.get().is_none() {
            self.failure.set(Some(reason));
        }
    }

    pub fn observe(self: &Rc<Self>, runtime: &Runtime) {
        let state = self.clone();
        runtime.set_promise_hook(Some(Box::new(move |_, event, _, _| {
            // Await and thenable assimilation can bypass the JS wrappers.
            // QuickJS reports creation and fulfillment, but neither rejection
            // nor disposal refunds a slot. Never retain a VM handle here.
            let pending = state.unfulfilled.get();
            match event {
                PromiseHookType::Init => {
                    if pending >= JOBS - state.timers.get() {
                        state.reject(Failure::Jobs);
                    }
                    state.unfulfilled.set(pending + 1);
                }
                PromiseHookType::Resolve => match pending.checked_sub(1) {
                    Some(count) => state.unfulfilled.set(count),
                    // A mismatched hook sequence invalidates the budget.
                    None => state.reject(Failure::Jobs),
                },
                _ => {}
            }
        })));
    }

    pub fn install(
        self: &Rc<Self>,
        ctx: Ctx<'_>,
    ) -> rquickjs::Result<Persistent<Function<'static>>> {
        let state = self.clone();
        let stop = Function::new(ctx.clone(), move |timer: bool| {
            state.reject(if timer {
                Failure::Timers
            } else {
                Failure::Jobs
            });
        })?;
        let state = self.clone();
        let resize = Function::new(ctx.clone(), move |_ctx: Ctx<'_>, count: usize| {
            // Check before inserting a timer and release on cancel or dispatch.
            // A pending promise includes its result even for internal await.
            if count > JOBS || state.unfulfilled.get() > JOBS - count {
                state.reject(Failure::Timers);
            }
            if state.failure().is_some() {
                return false;
            }
            #[cfg(feature = "reserved-vm")]
            if !_ctx.be_resize_timers(count) {
                state.reject(Failure::Timers);
                return false;
            }
            state.timers.set(count);
            true
        })?;
        let setup: Function = ctx.eval(include_str!("tasks.js"))?;
        let next: Function = setup.call((JOBS, stop, resize))?;
        Ok(Persistent::save(&ctx, next))
    }
}
