use super::*;
use crate::reader::navigation::LoadFailure;
use resources::StaticError;

#[repr(C)]
pub struct Counts {
    pub requests: usize,
    pub commits: usize,
}

/// # Safety
/// Borrow a live session on its owner thread between events.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_probe_counts(session: *const Session) -> Counts {
    // SAFETY: No event or delivery can mutate this reader during the call.
    let (requests, commits) = unsafe { session.as_ref() }
        .map(|s| s.reader.fixture_counts())
        .unwrap_or((usize::MAX, usize::MAX));
    Counts { requests, commits }
}

/// # Safety
/// Exclusively own the session and a distinct output slot on the main thread.
/// The job is unstarted or returned from preparation. Release the frame
/// and any new job independently. The original job remains with the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_probe_reply(
    session: *mut Session,
    job: *const Job,
    code: u8,
    next: *mut *mut Job,
) -> *mut Header {
    // SAFETY: Swift synchronizes with the worker before lending its job.
    let Some(next) = (unsafe { next.as_mut() }) else {
        return ptr::null_mut();
    };
    *next = ptr::null_mut();
    // SAFETY: The session is main-thread owned and the job has no session borrow.
    let (Some(s), Some(job)) = (unsafe { (session.as_mut(), job.as_ref()) }) else {
        return ptr::null_mut();
    };
    // Queue refusal delivers an unstarted job. Keep that failure intact,
    // and never publish for an earlier hop or another tab.
    if job.ready.is_none() || s.reader.pending().map(|(id, _)| id) != Some(job.id) {
        return ptr::null_mut();
    }
    let Some(generation) = s.generation.checked_add(1) else {
        return ptr::null_mut();
    };
    // Fixed replies only. Neither address text nor a fixture can select a
    // control or supply a diagnostic, redirect URL or document bytes.
    let failure = match code {
        1 | 2 => {
            let location = if code == 1 {
                "color.html"
            } else {
                "https://example.invalid/"
            };
            let load = s.reader.dispatch(job.id, Some(location));
            let frame = s.publish(generation);
            if let Some(load) = load {
                if frame.is_null() {
                    s.reader.cancel(load.ticket());
                } else {
                    *next = Job::allocate(load);
                }
            }
            return frame;
        }
        3 => LoadFailure::Certificate,
        4 => BrokerError::Response(StaticError::Status(404)).into(),
        5 => BrokerError::Transport.into(),
        _ => return ptr::null_mut(),
    };
    s.reader.fail(job.id, failure);
    s.publish(generation)
}
