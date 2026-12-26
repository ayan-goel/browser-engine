//! Run one queued job. The wrapper only offers to drain the whole queue,
//! which would skip the check after each job and the step limit per task.
use rquickjs::{Ctx, qjs};

/// Whether a job ran. An error means that the VM could not run it.
#[allow(unsafe_code)]
pub fn step(ctx: &Ctx<'_>) -> Result<bool, ()> {
    let mut owner = std::ptr::null_mut();
    // SAFETY: A live Ctx holds the runtime lock, so no other thread or guard
    // uses this runtime. QuickJS writes `owner` before every return and only
    // lends it. This function reads neither it nor any job value.
    let ran = unsafe {
        let runtime = qjs::JS_GetRuntime(ctx.as_raw().as_ptr());
        qjs::JS_ExecutePendingJob(runtime, &mut owner)
    };
    if ran < 0 {
        // Take the exception out, or the next evaluation would inherit it.
        drop(ctx.catch());
        return Err(());
    }
    Ok(ran > 0)
}
