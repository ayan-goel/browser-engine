//! Linked only into the standalone AppKit checks. All inputs except the
//! event name are scalars. No path, page text or payload can be supplied.
mod workflow;

use std::ffi::{CStr, c_char};
use workflow::Fixture;

#[repr(C)]
#[derive(Default)]
pub struct Receipt {
    request: u32,
    count: u32,
    status: [u8; 24],
    origin: [u8; 32],
    mode: [u8; 12],
    detail: [u8; 32],
}

fn field<const N: usize>(text: &str) -> [u8; N] {
    // Fail the test on drift from the fixed fixture bounds. Never truncate
    // an origin or filename to fit the native surface.
    assert!(text.len() < N);
    let mut bytes = [0; N];
    bytes[..text.len()].copy_from_slice(text.as_bytes());
    bytes
}

impl Receipt {
    fn ok(detail: &str) -> Self {
        Self {
            status: field("OK"),
            detail: field(detail),
            ..Self::default()
        }
    }
}

// SAFETY: Only the test executable exports this symbol. The callback is
// synchronous and the owner is dropped before control returns to Swift.
#[unsafe(no_mangle)]
pub extern "C" fn fixture_run(run: extern "C" fn(*mut Fixture)) {
    run(&mut Fixture::paired_windows());
}

/// # Safety
/// The Swift caller must use the live callback pointer exclusively on the
/// calling thread and pass a valid, NUL-terminated event for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fixture_step(
    fixture: *mut Fixture,
    private: bool,
    request: u32,
    event: *const c_char,
) -> Receipt {
    // SAFETY: The native driver runs serially within fixture_run, never
    // reenters during a step and borrows a Swift literal for this call.
    let (fixture, event) = unsafe { (&mut *fixture, CStr::from_ptr(event)) };
    fixture
        .step(private, request, event.to_str().expect("ASCII test event"))
        .unwrap_or_else(|error| Receipt {
            status: field(&format!("{error:?}")),
            ..Receipt::default()
        })
}
