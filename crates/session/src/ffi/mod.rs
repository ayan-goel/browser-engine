//! C interface for the shell. One thread owns a session. No Rust address
//! except the two opaque handles crosses the boundary.
mod effect;
mod input;
#[cfg(test)]
mod tests;

pub use effect::{Record, session_copy, session_next};
pub use input::{
    Receipt, session_activate, session_broker, session_command, session_navigate, session_pan,
    session_recipient, session_render, session_resize, session_scroll, session_search,
    session_view,
};

use crate::{Counter, Effect, Event, Tab, Viewport, wire};
use effect::Current;
use std::collections::VecDeque;
use std::sync::LazyLock;

/// Every tab in the process draws from this counter, whichever window or
/// launcher it uses. The shell cannot supply a document number.
static DOCUMENTS: LazyLock<Counter> = LazyLock::new(Counter::default);

pub const ACCEPTED: i32 = 0;
/// Effects are waiting. The event was not applied.
pub const BUSY: i32 = 1;
pub const INVALID: i32 = 2;

pub struct Session {
    tab: Tab,
    queue: VecDeque<(Effect, Vec<u8>)>,
    current: Option<Current>,
}

impl Session {
    /// Accept one event only after its predecessor's effects were taken.
    /// This bounds the queue to the effects of a single event and keeps a
    /// cancel from overtaking work the caller has not seen.
    fn apply(&mut self, event: Event) -> i32 {
        self.apply_with(|_| Some(event))
    }

    /// Busy preserves the last effect. An accepted event ends its copy
    /// lifetime even if the ticket is stale and needs no decoding.
    fn apply_with(&mut self, decode: impl FnOnce(&Tab) -> Option<Event>) -> i32 {
        if !self.queue.is_empty() {
            return BUSY;
        }
        self.current = None;
        let Some(event) = decode(&self.tab) else {
            return ACCEPTED;
        };
        let mut effects = VecDeque::from(self.tab.handle(event));
        while let Some(effect) = effects.pop_front() {
            match wire::encode(self.tab.id(), &effect) {
                Some(Err(reason)) => {
                    // Nothing can be sent, so answer in the service's place.
                    // The tab then fails the load or halts the page.
                    if let Effect::Scan { ticket, .. }
                    | Effect::Raster { ticket, .. }
                    | Effect::Script { ticket, .. } = effect
                        && let Some(awaiting) = self.tab.awaiting(ticket)
                    {
                        let reply = wire::decode(self.tab.id(), ticket, awaiting, Err(reason));
                        effects.extend(self.tab.handle(reply));
                    }
                }
                Some(Ok(packet)) => self.queue.push_back((effect, packet)),
                None => self.queue.push_back((effect, vec![])),
            }
        }
        ACCEPTED
    }
}

/// Start a connection's operation counter after `last`.
#[unsafe(no_mangle)]
pub extern "C" fn session_launcher_new(last: u64) -> *mut Counter {
    Box::into_raw(Box::new(Counter::after(last)))
}

/// Draw a number for a call made outside any session. Zero is exhaustion.
///
/// # Safety
/// The handle is a live `session_launcher_new` result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_launcher_next(launcher: *const Counter) -> u64 {
    // SAFETY: The caller keeps the counter alive. Its updates are atomic.
    unsafe { launcher.as_ref() }
        .and_then(Counter::allocate)
        .unwrap_or(0)
}

/// # Safety
/// The handle is null or a live `session_launcher_new` result, released once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_launcher_free(launcher: *mut Counter) {
    if !launcher.is_null() {
        // SAFETY: The caller returns its sole ownership. Sessions hold their
        // own reference to the count and may outlive this handle.
        drop(unsafe { Box::from_raw(launcher) });
    }
}

/// Null for a zero tab, an invalid size or a missing launcher.
///
/// # Safety
/// The launcher is null or a live `session_launcher_new` result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_new(
    tab: u64,
    width: u16,
    height: u16,
    launcher: *const Counter,
) -> *mut Session {
    // SAFETY: The counter is live for this call and only cloned from it.
    let renders = unsafe { launcher.as_ref() }.cloned();
    let tab = renders.and_then(|renders| {
        let viewport = Viewport::new(width, height)?;
        Tab::new(tab, viewport, DOCUMENTS.clone(), renders)
    });
    match tab {
        Some(tab) => Box::into_raw(Box::new(Session {
            tab,
            queue: VecDeque::new(),
            current: None,
        })),
        None => std::ptr::null_mut(),
    }
}

/// Apply a close command and drain it first. Freeing sends no cancel.
///
/// # Safety
/// The handle is null or a live `session_new` result, released once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_free(session: *mut Session) {
    if !session.is_null() {
        // SAFETY: The caller returns its sole ownership with no call active.
        drop(unsafe { Box::from_raw(session) });
    }
}
