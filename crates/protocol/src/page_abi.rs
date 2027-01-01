//! Native Pages.h boundary. The caller supplies its own pending operation,
//! role and window. No reply chooses its allocation budget or authority.
use crate::{Error, Failure, Operation, PageFrame, PageScan, Phase, ScriptReply, Window};
use std::ptr;

mod owned;
use owned::{Frame, Names, Owned};

#[repr(C)]
struct PageOperation {
    tab: u64,
    document: u64,
    operation: u64,
}

const ACCEPTED: i32 = 0;
const INVALID: i32 = 1;
const DOCUMENT_FAILED: i32 = 2;
const LAYOUT_FAILED: i32 = 3;
const HEADER: usize = 32;
/// One run of a page's scripts, which answers with no frame and no names.
const SCRIPTS: u32 = 12;

fn phase(mode: u32) -> Result<Phase, Error> {
    match mode {
        1 => Ok(Phase::Sheets),
        2 => Ok(Phase::Images),
        _ => Err(Error::Unauthorized),
    }
}

// SAFETY: Pages.h reserves these symbols and specifies the C layouts.
#[unsafe(no_mangle)]
extern "C" fn page_reply_limit(mode: u32, window: Window) -> usize {
    match mode {
        // Drawing densely changes no size. The window already counts pixels.
        3 | 9 | 10 => PageFrame::max_reply(window).unwrap_or(0),
        SCRIPTS if window.pixel_bytes().is_ok() => ScriptReply::MAX_REPLY,
        _ if phase(mode).is_ok() && window.pixel_bytes().is_ok() => PageScan::MAX_REPLY,
        _ => 0,
    }
}

/// The caller owns the readable input and a separate writable pointer slot.
/// A failed read must never leave an earlier success in that slot.
unsafe fn read<T, S>(
    id: PageOperation,
    bytes: *const u8,
    count: usize,
    limit: usize,
    out: *mut *const T,
    decode: impl FnOnce(&[u8], Operation) -> Result<Owned<T, S>, Error>,
) -> i32 {
    if out.is_null() {
        return INVALID;
    }
    // SAFETY: The non-null output slot is aligned and writable by contract.
    unsafe { out.write(ptr::null()) };
    if bytes.is_null() || !(HEADER..=limit).contains(&count) {
        return INVALID;
    }
    let Ok(op) = Operation::new(id.tab, id.document, id.operation) else {
        return INVALID;
    };
    // SAFETY: The caller keeps count bytes alive and immutable for this
    // call. The independent limit above fits isize even on 32-bit hosts.
    let packet = unsafe { std::slice::from_raw_parts(bytes, count) };
    // Avoid even a bounded pixel allocation on a truncated pipe transfer.
    if packet[28..HEADER] != ((count - HEADER) as u32).to_le_bytes() {
        return INVALID;
    }
    match decode(packet, op) {
        Ok(value) => {
            // SAFETY: Owned starts with the C view. Only its matching free
            // function may reclaim the allocation after publication.
            unsafe { out.write(Box::into_raw(Box::new(value)).cast()) };
            ACCEPTED
        }
        Err(Error::Rejected(Failure::Document)) => DOCUMENT_FAILED,
        Err(Error::Rejected(Failure::Layout)) => LAYOUT_FAILED,
        Err(_) => INVALID,
    }
}

// SAFETY: The caller follows Pages.h buffer and ownership requirements.
#[unsafe(no_mangle)]
unsafe extern "C" fn page_frame_read(
    id: PageOperation,
    window: Window,
    bytes: *const u8,
    count: usize,
    out: *mut *const Frame,
) -> i32 {
    let limit = page_reply_limit(3, window);
    // SAFETY: Both pointers are borrowed only for this call.
    unsafe {
        read(id, bytes, count, limit, out, |input, op| {
            Owned::frame(PageFrame::read(input, op, window)?)
        })
    }
}

// SAFETY: The caller follows Pages.h and supplies its own requested column.
#[unsafe(no_mangle)]
unsafe extern "C" fn page_panned_read(
    id: PageOperation,
    window: Window,
    left: u32,
    bytes: *const u8,
    count: usize,
    out: *mut *const Frame,
) -> i32 {
    // SAFETY: The same input and output lifetimes apply as for page_frame_read.
    unsafe {
        read(
            id,
            bytes,
            count,
            page_reply_limit(10, window),
            out,
            |input, op| Owned::frame(PageFrame::read_panned(input, op, window, left)?),
        )
    }
}

// SAFETY: The caller follows Pages.h buffer and ownership requirements.
#[unsafe(no_mangle)]
unsafe extern "C" fn page_names_read(
    id: PageOperation,
    mode: u32,
    bytes: *const u8,
    count: usize,
    out: *mut *const Names,
) -> i32 {
    // SAFETY: Both pointers are borrowed only for this call.
    unsafe {
        read(id, bytes, count, PageScan::MAX_REPLY, out, |input, op| {
            Owned::names(PageScan::read_names(input, op, phase(mode)?)?)
        })
    }
}

/// Check a reply of the script worker. The session decodes it again.
// SAFETY: The caller keeps count bytes readable for this call.
#[unsafe(no_mangle)]
unsafe extern "C" fn page_script_check(id: PageOperation, bytes: *const u8, count: usize) -> i32 {
    if bytes.is_null() || !(HEADER..=ScriptReply::MAX_REPLY).contains(&count) {
        return INVALID;
    }
    // SAFETY: Checked for null and bounded just above.
    let packet = unsafe { std::slice::from_raw_parts(bytes, count) };
    let reply = Operation::new(id.tab, id.document, id.operation)
        .and_then(|op| ScriptReply::read(packet, op));
    if reply.is_ok() { ACCEPTED } else { INVALID }
}

// SAFETY: Only one free of the original accepted pointer is permitted.
#[unsafe(no_mangle)]
unsafe extern "C" fn page_frame_free(frame: *const Frame) {
    if !frame.is_null() {
        // SAFETY: Recover the complete allocation from its first field.
        drop(unsafe { Box::from_raw(frame.cast_mut().cast::<owned::FrameOwner>()) });
    }
}

// SAFETY: Only one free of the original accepted pointer is permitted.
#[unsafe(no_mangle)]
unsafe extern "C" fn page_names_free(names: *const Names) {
    if !names.is_null() {
        // SAFETY: Recover the complete allocation from its first field.
        drop(unsafe { Box::from_raw(names.cast_mut().cast::<owned::NamesOwner>()) });
    }
}
