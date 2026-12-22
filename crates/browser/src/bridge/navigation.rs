use super::{Header, Painter, Session, ptr};
use crate::reader::navigation::{
    Ticket,
    prepare::{Completion, Load},
};
use resources::broker::BrokerError;

// A job owns everything the worker may touch. In particular it never holds a
// session pointer, a borrowed frame, or a callback into the view.
pub struct Job {
    id: Ticket,
    input: Option<Load>,
    ready: Option<(Completion, Painter)>,
}

/// # Safety
/// The main thread must exclusively own the session. Free each returned job once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_dispatch(session: *mut Session) -> *mut Job {
    // SAFETY: Dispatch runs between main-thread events without callbacks.
    let Some(s) = (unsafe { session.as_mut() }) else {
        return ptr::null_mut();
    };
    let Some((id, _)) = s.reader.pending() else {
        return ptr::null_mut();
    };
    let Some(input) = s.reader.dispatch(id, None) else {
        return ptr::null_mut();
    };
    Job::allocate(input)
}

impl Job {
    fn allocate(input: Load) -> *mut Job {
        Box::into_raw(Box::new(Self {
            id: input.ticket(),
            input: Some(input),
            ready: None,
        }))
    }
}

/// # Safety
/// The worker exclusively owns this job until the call returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_prepare(job: *mut Job) {
    // SAFETY: The main thread cannot deliver or release a running job.
    let Some(job) = (unsafe { job.as_mut() }) else {
        return;
    };
    if let Some(load) = job.input.take()
        && let Ok(painter) = Painter::new()
        && let Some(result) = load.prepare(&|text, font| painter.measure(text, font))
    {
        job.ready = Some((result, painter));
    }
}

/// # Safety
/// Exclusively borrow the session, a returned or unstarted job and a distinct
/// writable frame slot on the main thread. Release any returned frame once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_deliver(
    session: *mut Session,
    job: *mut Job,
    frame: *mut *mut Header,
) -> bool {
    // SAFETY: The caller synchronizes with preparation and owns all three slots.
    let (Some(s), Some(job), Some(frame)) =
        (unsafe { (session.as_mut(), job.as_mut(), frame.as_mut()) })
    else {
        return false;
    };
    *frame = ptr::null_mut();
    // INVARIANT: Stale success and failure must both leave frame generation,
    // prefix measurements, pixel borrows and the current history plan intact.
    if s.reader.pending().map(|(id, _)| id) != Some(job.id) {
        return false;
    }
    let Some(next) = s.generation.checked_add(1) else {
        s.reader.cancel(job.id);
        return true;
    };
    if let Some((result, painter)) = job.ready.take() {
        if s.reader
            .commit(result, &|text, font| painter.measure(text, font))
        {
            // Glyph masks contain text. Only a successful replacement may
            // exchange the document's painter for the worker's clean cache.
            s.painter = painter;
        }
    } else {
        // Admission refusal or a lost preparation has no publishable scene.
        // Report it against this ticket without consuming a history entry.
        s.reader.fail(job.id, BrokerError::NotReady);
    }
    *frame = s.publish(next);
    true
}

/// # Safety
/// Return the job once, after any preparation and delivery have finished.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_job_free(job: *mut Job) {
    if !job.is_null() {
        // SAFETY: The sole owner has ended all borrows, even on cancellation.
        drop(unsafe { Box::from_raw(job) });
    }
}

#[cfg(any(test, feature = "navigation-probe"))]
mod probe;

#[cfg(test)]
mod probe_tests;
