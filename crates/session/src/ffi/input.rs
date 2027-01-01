mod receipt;
mod search;
pub use receipt::Receipt;
pub use search::{session_recipient, session_search};

use super::{INVALID, Session};
use crate::{Event, Reason, Scale, Ticket, Viewport, wire};
use std::slice;

pub(super) const MAX_URL: usize = 8192;

/// Borrow caller bytes for one call. Refuse the length before touching them.
///
/// # Safety
/// A nonnull pointer has `length` readable bytes, unchanged during the call.
unsafe fn borrow<'a>(bytes: *const u8, length: usize, limit: usize) -> Option<&'a [u8]> {
    if length == 0 {
        return Some(&[]);
    }
    if bytes.is_null() || length > limit {
        return None;
    }
    // SAFETY: The caller guarantees this range, now known to be bounded.
    Some(unsafe { slice::from_raw_parts(bytes, length) })
}

/// Submit an absolute address. Text that is too long or not UTF-8 is
/// refused in the same visible way as any other bad address.
///
/// # Safety
/// The session is live and exclusively borrowed. See [`borrow`] for the text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_navigate(
    session: *mut Session,
    text: *const u8,
    length: usize,
) -> i32 {
    // SAFETY: The caller supplies both under the contract above.
    let (session, text) = unsafe { (session.as_mut(), borrow(text, length, MAX_URL)) };
    let Some(session) = session else {
        return INVALID;
    };
    let address = text.and_then(|text| std::str::from_utf8(text).ok());
    session.apply(Event::Navigate {
        address: address.unwrap_or_default().to_owned(),
    })
}

/// Commands without coordinates. Only Retry reads `value`, its offer.
///
/// # Safety
/// The session is null or live and exclusively borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_command(session: *mut Session, command: u32, value: u64) -> i32 {
    // SAFETY: The caller holds the only reference for this call.
    let Some(session) = (unsafe { session.as_mut() }) else {
        return INVALID;
    };
    session.apply(match command {
        1 => Event::Back,
        2 => Event::Forward,
        3 => Event::Reload,
        4 => Event::Retry { offer: value },
        5 => Event::Stop,
        6 => Event::Close,
        _ => return INVALID,
    })
}

/// # Safety
/// The session is null or live and exclusively borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_activate(
    session: *mut Session,
    document: u64,
    operation: u64,
    x: u16,
    y: u16,
) -> i32 {
    // SAFETY: The caller holds the only reference for this call.
    let Some(session) = (unsafe { session.as_mut() }) else {
        return INVALID;
    };
    session.apply(Event::Activate {
        document,
        operation,
        x,
        y,
    })
}

/// Say that this package has a script worker. Off until then.
///
/// # Safety
/// The session is null or live and exclusively borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_run_scripts(session: *mut Session, on: bool) -> i32 {
    // SAFETY: The caller holds the only reference for this call.
    let Some(session) = (unsafe { session.as_mut() }) else {
        return INVALID;
    };
    session.tab.run_scripts(on);
    super::ACCEPTED
}

/// # Safety
/// The session is null or live and exclusively borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_resize(session: *mut Session, width: u16, height: u16) -> i32 {
    // SAFETY: The caller passes its own exclusive session on.
    unsafe { session_view(session, width, height, 10) }
}

/// Frame pixels and their density in tenths of a pixel per CSS pixel.
///
/// # Safety
/// The session is null or live and exclusively borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_view(
    session: *mut Session,
    width: u16,
    height: u16,
    tenths: u8,
) -> i32 {
    // SAFETY: The caller holds the only reference for this call.
    let session = unsafe { session.as_mut() };
    let viewport = Scale::new(tenths).and_then(|scale| Viewport::scaled(width, height, scale));
    match (session, viewport) {
        (Some(session), Some(viewport)) => session.apply(Event::Resize(viewport)),
        _ => INVALID,
    }
}

/// # Safety
/// The session is null or live and exclusively borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_scroll(session: *mut Session, document: u64, offset: u32) -> i32 {
    // SAFETY: The caller holds the only reference for this call.
    match unsafe { session.as_mut() } {
        Some(session) => session.apply(Event::Scroll { document, offset }),
        None => INVALID,
    }
}

/// # Safety
/// The session is null or live and exclusively borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_pan(
    session: *mut Session,
    document: u64,
    delta: i32,
    offset: u32,
) -> i32 {
    // SAFETY: The shell owns the session exclusively during dispatch.
    match unsafe { session.as_mut() } {
        Some(session) => session.apply(Event::Pan {
            document,
            delta,
            offset,
        }),
        None => INVALID,
    }
}

/// Deliver a broker receipt. An unreadable one fails the operation it names.
/// Rejecting only the call would leave the tab waiting for good.
///
/// # Safety
/// The session is null or live and exclusively borrowed. The receipt is null
/// or readable, and its two buffers follow [`borrow`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_broker(session: *mut Session, receipt: *const Receipt) -> i32 {
    // SAFETY: The caller supplies a live owner and a separate record.
    let (Some(session), Some(receipt)) = (unsafe { (session.as_mut(), receipt.as_ref()) }) else {
        return INVALID;
    };
    let ticket = Ticket {
        document: receipt.document,
        operation: receipt.operation,
    };
    session.apply_with(|tab| {
        // INVARIANT: No URL or body access until this tab expects the
        // exact broker call. The load checks again before changing state.
        let role = tab.broker_role(ticket)?;
        // SAFETY: The caller keeps both ranges valid for this synchronous call.
        let result = unsafe { receipt::decode(receipt, role) };
        Some(Event::Broker { ticket, result })
    })
}

/// Deliver a launcher result. Status zero requires the complete reply bytes,
/// which are validated here before any pixel becomes visible.
///
/// # Safety
/// The session is null or live and exclusively borrowed. The reply follows
/// [`borrow`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_render(
    session: *mut Session,
    document: u64,
    operation: u64,
    status: u32,
    reply: *const u8,
    length: usize,
) -> i32 {
    // SAFETY: The caller holds the only reference for this call.
    let Some(session) = (unsafe { session.as_mut() }) else {
        return INVALID;
    };
    let ticket = Ticket {
        document,
        operation,
    };
    // A retired reply must respect the same queue and copy lifetime as
    // a current one, without borrowing or decoding a possible 16 MiB frame.
    session.apply_with(|tab| {
        let awaiting = tab.awaiting(ticket)?;
        let reply = match status {
            // SAFETY: The caller keeps the bounded reply readable through this call.
            0 => {
                unsafe { borrow(reply, length, wire::max_reply(awaiting)) }.ok_or(Reason::Renderer)
            }
            2 => Err(Reason::TimedOut),
            3 => Err(Reason::Unavailable),
            _ => Err(Reason::Renderer),
        };
        Some(wire::decode(tab.id(), ticket, awaiting, reply))
    })
}
