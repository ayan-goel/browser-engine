use super::{INVALID, Session};
use crate::{BrokerFailure, Event, Reason, Received, Ticket, Viewport, wire};
use resources::{MediaType, Url};
use std::slice;

const MAX_URL: usize = 8192;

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

/// # Safety
/// The session is null or live and exclusively borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_resize(session: *mut Session, width: u16, height: u16) -> i32 {
    // SAFETY: The caller holds the only reference for this call.
    let session = unsafe { session.as_mut() };
    match (session, Viewport::new(width, height)) {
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

#[repr(C)]
pub struct Receipt {
    pub document: u64,
    pub operation: u64,
    pub status: u32,
    pub http_status: u16,
    pub media: u16,
    pub url: *const u8,
    pub url_length: usize,
    pub body: *const u8,
    pub body_length: usize,
    pub style_blocks: u8,
}

fn failure(receipt: &Receipt) -> BrokerFailure {
    match receipt.status {
        1 => BrokerFailure::Denied,
        2 => BrokerFailure::Dns,
        3 => BrokerFailure::Transport,
        4 => BrokerFailure::Protocol,
        5 => BrokerFailure::Certificate,
        6 => BrokerFailure::Status(receipt.http_status),
        7 => BrokerFailure::Policy,
        8 => BrokerFailure::Limit,
        9 => BrokerFailure::Timeout,
        _ => BrokerFailure::Lost,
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
    // INVARIANT: only a successful HTML open can set document policy.
    // A malformed local failure cannot turn into permission to continue.
    let html = receipt.status == 0 && receipt.operation == 1 && receipt.media == 1;
    let result = if receipt.style_blocks > 3 || (!html && receipt.style_blocks != 0) {
        Err(BrokerFailure::Lost)
    } else if html && receipt.body_length > protocol::PageRequest::MAX_HTML {
        // Refuse before copying a document the renderer cannot accept.
        Err(BrokerFailure::Limit)
    } else if receipt.status == 0 {
        // SAFETY: Both ranges stay valid through this call. Only copies of
        // them reach the tab.
        unsafe { received(receipt) }.ok_or(BrokerFailure::Lost)
    } else {
        Err(failure(receipt))
    };
    session.apply(Event::Broker {
        ticket: Ticket {
            document: receipt.document,
            operation: receipt.operation,
        },
        result,
    })
}

/// # Safety
/// Both buffers in the receipt follow [`borrow`].
unsafe fn received(receipt: &Receipt) -> Option<Received> {
    // SAFETY: Forwarded unchanged from the caller's contract.
    let (url, body) = unsafe {
        (
            borrow(receipt.url, receipt.url_length, MAX_URL)?,
            borrow(receipt.body, receipt.body_length, resources::page::PACKET)?,
        )
    };
    let media = match receipt.media {
        1 => MediaType::Html,
        2 => MediaType::Css,
        3 => MediaType::Png,
        4 => MediaType::Jpeg,
        5 => MediaType::Gif,
        _ => return None,
    };
    Some(Received {
        final_url: Url::parse(std::str::from_utf8(url).ok()?).ok()?,
        media,
        body: body.to_vec(),
        style_blocks: receipt.style_blocks,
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
    // Decide before decoding, so a retired reply costs no 16 MiB copy.
    let Some(awaiting) = session.tab.awaiting(ticket) else {
        return super::ACCEPTED;
    };
    if !session.queue.is_empty() {
        return super::BUSY;
    }
    // SAFETY: The caller keeps the reply readable through this call.
    let reply = unsafe { borrow(reply, length, wire::max_reply(awaiting)) };
    let reply = match status {
        0 => reply.ok_or(Reason::Renderer),
        2 => Err(Reason::TimedOut),
        3 => Err(Reason::Unavailable),
        _ => Err(Reason::Renderer),
    };
    let event = wire::decode(session.tab.id(), ticket, awaiting, reply);
    session.apply(event)
}
