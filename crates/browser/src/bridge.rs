use crate::reader::Reader;
use std::ffi::{CStr, CString, c_char};
use std::ptr;

type Measure = extern "C" fn(*const c_char, f64, bool, bool, bool) -> f64;

// SAFETY: Reader.h reserves these four C symbols for this static library.
// Handles stay opaque so Swift cannot depend on the Rust struct layout.
#[unsafe(no_mangle)]
pub extern "C" fn reader_new() -> *mut Reader {
    Reader::new().map_or(ptr::null_mut(), |reader| Box::into_raw(Box::new(reader)))
}

/// # Safety
/// The handle must be null or a live reader_new result with no calls in flight.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_free(reader: *mut Reader) {
    if !reader.is_null() {
        // SAFETY: The host transfers its only ownership back at view teardown.
        drop(unsafe { Box::from_raw(reader) });
    }
}

/// # Safety
/// Only return unchanged reader_event allocations once. Null is a no-op.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_release(snapshot: *mut c_char) {
    if !snapshot.is_null() {
        // SAFETY: The caller has finished copying this Rust-owned C string.
        drop(unsafe { CString::from_raw(snapshot) });
    }
}

/// # Safety
/// The handle is uniquely borrowed for this call. Action must be a valid C
/// string or null. The callback cannot retain text or reenter this reader.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reader_event(
    reader: *mut Reader,
    action: *const c_char,
    a: f64,
    b: f64,
    measure: Option<Measure>,
) -> *mut c_char {
    // SAFETY: The main-thread owner serializes events and retains the view.
    let (Some(reader), Some(measure)) = (unsafe { reader.as_mut() }, measure) else {
        return ptr::null_mut();
    };
    if action.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: Swift supplies a temporary null-terminated action during dispatch.
    let Ok(name) = unsafe { CStr::from_ptr(action) }.to_str() else {
        return ptr::null_mut();
    };
    reader.event(name, a, b, &|text, font| {
        let Ok(text) = CString::new(text) else {
            return 0.;
        };
        measure(text.as_ptr(), font.size, font.bold, font.italic, font.mono)
    });
    serde_json::to_vec(&reader.snapshot())
        .ok()
        .and_then(|bytes| CString::new(bytes).ok())
        .map_or(ptr::null_mut(), CString::into_raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" fn measure(_: *const c_char, _: f64, _: bool, _: bool, _: bool) -> f64 {
        42.
    }

    #[test]
    fn snapshot_is_owned_and_null_inputs_do_not_dispatch() {
        let reader = reader_new();
        assert!(!reader.is_null());
        // SAFETY: This test owns the handle exclusively and releases each allocation once.
        unsafe {
            assert!(reader_event(reader, ptr::null(), 0., 0., Some(measure)).is_null());
            let frame = reader_event(reader, c"resize".as_ptr(), 640., 400., Some(measure));
            assert!(!frame.is_null());
            reader_free(reader);
            let json: serde_json::Value =
                serde_json::from_slice(CStr::from_ptr(frame).to_bytes()).unwrap();
            assert_eq!(json["canBack"], false);
            assert!(!json["scene"]["runs"].as_array().unwrap().is_empty());
            reader_release(frame);
        }
    }
}
