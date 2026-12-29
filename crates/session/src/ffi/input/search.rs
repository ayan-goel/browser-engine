use super::{Event, INVALID, Session, Ticket, borrow};

/// Copy only the checked recipient for the trusted editor. No state
/// change or network effect until a separate submit gesture.
///
/// # Safety
/// The session is null or live. The output has capacity writable bytes
/// outside the session and is exclusively borrowed for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_recipient(
    session: *const Session,
    document: u64,
    operation: u64,
    x: u16,
    y: u16,
    output: *mut u8,
    capacity: usize,
) -> usize {
    // SAFETY: The caller retains the session throughout the read.
    let Some(session) = (unsafe { session.as_ref() }) else {
        return 0;
    };
    if !session.queue.is_empty() || output.is_null() {
        return 0;
    }
    let Some(origin) = session.tab.recipient(
        Ticket {
            document,
            operation,
        },
        x,
        y,
    ) else {
        return 0;
    };
    if origin.len() > capacity {
        return 0;
    }
    // SAFETY: The caller's buffer fits the entire non-overlapping origin.
    unsafe { std::ptr::copy_nonoverlapping(origin.as_ptr(), output, origin.len()) };
    origin.len()
}

/// # Safety
/// The caller exclusively owns the session and keeps the input readable
/// for this call. No editor buffer survives in the renderer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_search(
    session: *mut Session,
    document: u64,
    operation: u64,
    x: u16,
    y: u16,
    text: *const u8,
    length: usize,
) -> i32 {
    // SAFETY: Check the same input limit before reading caller memory.
    let (session, bytes) = unsafe {
        (
            session.as_mut(),
            borrow(text, length, resources::Search::MAX_BYTES),
        )
    };
    let Some(session) = session else {
        return INVALID;
    };
    let Some(text) = bytes.and_then(|b| std::str::from_utf8(b).ok()) else {
        return INVALID;
    };
    session.apply(Event::Search {
        ticket: Ticket {
            document,
            operation,
        },
        x,
        y,
        text: text.to_owned(),
    })
}
