//! C entry points for the Mac test alone. Browser.app never links this file,
//! and a caller can choose only a compiled fixture and a compiled action.
// The portable host also checks exit codes and encodes worker replies.
#[allow(dead_code)]
#[path = "../../../crates/script/tests/host/peer.rs"]
mod peer;
#[path = "../../../crates/script/tests/host/slot.rs"]
mod slot;
#[allow(dead_code)]
#[path = "../../../crates/script/src/wire.rs"]
mod wire;

// Retain the reader's C exports in the same static library.
pub use browser;

use peer::{Event, Peer};
use slot::Slot;
use std::ffi::{CStr, OsStr, c_char, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use wire::{Action, Phase, Reply};

pub struct ScriptTab {
    worker: PathBuf,
    slot: Slot,
    peer: Option<Peer>,
    submissions: u8,
}

pub struct ScriptEvent(Event);

type Wake = extern "C" fn(*const c_void, *mut ScriptEvent);

// The Swift owner outlives every reading thread, and Wake only hands the
// event to the main queue. The pointer is never followed in Rust.
struct Context(*const c_void);
// SAFETY: Rust moves this opaque value to one thread and passes it to Wake.
unsafe impl Send for Context {}

impl Context {
    fn pointer(&self) -> *const c_void {
        self.0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn script_tab_new(worker: *const c_char) -> *mut ScriptTab {
    // SAFETY: Swift passes a NUL-terminated path for this call only.
    let worker = unsafe { CStr::from_ptr(worker) };
    Box::into_raw(Box::new(ScriptTab {
        worker: OsStr::from_bytes(worker.to_bytes()).into(),
        slot: Slot::default(),
        peer: None,
        submissions: 0,
    }))
}

/// # Safety
/// `tab` must come from `script_tab_new` and must not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn script_tab_free(tab: *mut ScriptTab) {
    // SAFETY: The caller returns ownership once.
    drop(unsafe { Box::from_raw(tab) });
}

/// Kill the current worker, then refuse everything it already sent.
#[unsafe(no_mangle)]
pub extern "C" fn script_tab_retire(tab: &mut ScriptTab) {
    tab.slot.retire();
    tab.submissions = 0;
    if let Some(mut old) = tab.peer.take() {
        // This aborts the test if a stopped callback reached its deadline
        // first, because that would not demonstrate navigation.
        old.kill();
    }
}

/// # Safety
/// `name` must be NUL-terminated. `context` must outlive the worker.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn script_tab_open(
    tab: &mut ScriptTab,
    name: *const c_char,
    context: *const c_void,
    wake: Wake,
) {
    script_tab_retire(tab);
    let request = tab.slot.open();
    // SAFETY: The caller provides a NUL-terminated fixture name.
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap();
    let context = Context(context);
    let mut peer = Peer::start(&tab.worker, name, request.document, move |event| {
        wake(
            context.pointer(),
            Box::into_raw(Box::new(ScriptEvent(event))),
        );
    });
    peer.send(request);
    tab.peer = Some(peer);
}

#[unsafe(no_mangle)]
pub extern "C" fn script_tab_send(tab: &mut ScriptTab, turn: bool) -> bool {
    let action = if turn { Action::Turn } else { Action::Input };
    let (Some(peer), Some(request)) = (&mut tab.peer, tab.slot.issue(action)) else {
        return false;
    };
    peer.send(request);
    true
}

/// Consume one event. Only the current operation can change the tab.
///
/// # Safety
/// `event` must come from Wake and must not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn script_tab_deliver(tab: &mut ScriptTab, event: *mut ScriptEvent) -> bool {
    // SAFETY: Wake transferred this allocation to the caller once.
    match unsafe { Box::from_raw(event) }.0 {
        Event::Reply(reply, pixels) => {
            let count = reply.submissions;
            let accepted = tab.slot.deliver(reply, pixels);
            if accepted {
                tab.submissions = count;
            }
            accepted
        }
        Event::Closed => false,
    }
}

/// 1 for a callback still running, 2 for a finished task and 0 for the end.
#[unsafe(no_mangle)]
pub extern "C" fn script_event_kind(event: &ScriptEvent) -> u8 {
    match event.0 {
        Event::Reply(
            Reply {
                phase: Phase::Running,
                ..
            },
            _,
        ) => 1,
        Event::Reply(..) => 2,
        Event::Closed => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn script_tab_document(tab: &ScriptTab) -> u32 {
    tab.slot.document()
}

#[unsafe(no_mangle)]
pub extern "C" fn script_tab_commits(tab: &ScriptTab) -> usize {
    tab.slot.commits()
}

#[unsafe(no_mangle)]
pub extern "C" fn script_tab_submissions(tab: &ScriptTab) -> u8 {
    tab.submissions
}

/// Borrow one RGBA frame until the next call that takes a mutable tab.
#[unsafe(no_mangle)]
pub extern "C" fn script_tab_pixels(tab: &ScriptTab) -> *const u8 {
    tab.slot.frame().map_or(std::ptr::null(), <[u8]>::as_ptr)
}
