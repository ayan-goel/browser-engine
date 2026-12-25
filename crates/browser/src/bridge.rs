mod metadata;
mod navigation;
mod sketch;
#[cfg(test)]
mod sketch_tests;
#[cfg(test)]
mod tests;

use crate::reader::Reader;
use engine::paint::{Painter, View};
use metadata::{Header, Metadata};
use std::ffi::{CStr, c_char};
use std::ptr;

pub struct Session {
    reader: Reader,
    painter: Painter,
    generation: u64,
    pixels: Vec<u8>,
}

// SAFETY: Reader.h reserves these symbols. Only opaque handles and explicitly
// laid out metadata cross the boundary. The session stays on the main thread.
#[unsafe(no_mangle)]
pub extern "C" fn reader_new() -> *mut Session {
    let (Ok(reader), Ok(painter)) = (Reader::new(), Painter::new()) else {
        return ptr::null_mut();
    };
    Box::into_raw(Box::new(Session {
        reader,
        painter,
        generation: 0,
        pixels: Vec::new(),
    }))
}

/// # Safety
/// The handle must be null or a live reader_new result with no calls in flight.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_free(reader: *mut Session) {
    if !reader.is_null() {
        // SAFETY: The view gives back its sole ownership at teardown.
        drop(unsafe { Box::from_raw(reader) });
    }
}

/// # Safety
/// Return each snapshot allocation once, after copying all borrowed data.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_release(header: *const Header) {
    if !header.is_null() {
        // SAFETY: The repr(C) header is the first field of the original Box.
        drop(unsafe { Box::from_raw(header.cast_mut().cast::<Metadata>()) });
    }
}

/// # Safety
/// Borrow a live session exclusively. Action must be null or a valid C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_event(
    session: *mut Session,
    action: *const c_char,
    a: f64,
    b: f64,
) -> *mut Header {
    // SAFETY: AppKit serializes events and cannot reenter through measurement.
    let Some(s) = (unsafe { session.as_mut() }) else {
        return ptr::null_mut();
    };
    if action.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: The caller retains the temporary string through this dispatch.
    let Ok(name) = unsafe { CStr::from_ptr(action) }.to_str() else {
        return ptr::null_mut();
    };
    let Some(next) = s.generation.checked_add(1) else {
        return ptr::null_mut();
    };
    let measure = |text: &str, font| s.painter.measure(text, font);
    if let Some(id) = s.reader.begin(s.reader.document(), name, a, b, &measure) {
        s.reader.finish_local(id, &measure);
    }
    s.publish(next)
}

impl Session {
    pub(crate) fn can_keep_closed(&self, generation: u64, key: &str) -> bool {
        self.generation == generation && !self.reader.history_contains(key)
    }

    fn publish(&mut self, next: u64) -> *mut Header {
        self.generation = next;
        self.pixels = Vec::new();
        let pending = self.reader.pending().map(|(_, label)| label);
        Metadata::allocate(self.reader.snapshot(), next, pending).unwrap_or(ptr::null_mut())
    }
}

/// # Safety
/// The session is live and not being mutated. Prefix length uses UTF-16 units.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_prefix(
    session: *const Session,
    generation: u64,
    index: usize,
    units: usize,
) -> f64 {
    // SAFETY: The selected view owns the session for this entire call.
    let Some(s) = (unsafe { session.as_ref() }).filter(|s| s.generation == generation) else {
        return 0.;
    };
    let Some(run) = s.reader.snapshot().scene.runs.get(index) else {
        return 0.;
    };
    let mut end = 0;
    let mut count = 0;
    for c in run.text.chars() {
        count += c.len_utf16();
        if count > units {
            break;
        }
        end += c.len_utf8();
    }
    run.prefix(end, &|text, font| s.painter.measure(text, font))
}

/// # Safety
/// Borrow the live session exclusively. Copy the returned width × height × 4
/// bytes before another render, event, delivery or free. Null means no frame is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_pixels(
    session: *mut Session,
    generation: u64,
    width: usize,
    height: usize,
    backing: f64,
) -> *const u8 {
    // SAFETY: The caller owns a live session and no previous pixel borrow.
    let Some(s) = (unsafe { session.as_mut() }).filter(|s| s.generation == generation) else {
        return ptr::null();
    };
    let frame = s.reader.snapshot();
    let view = View {
        width,
        height,
        scale: backing * frame.zoom,
        scroll: frame.scroll,
        focus: frame.focus,
    };
    let Ok(pixels) = s.painter.render(frame.scene, s.reader.images(), view) else {
        return ptr::null();
    };
    s.pixels = pixels;
    s.pixels.as_ptr()
}
