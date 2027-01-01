//! Service-only ABI. One process pool owns admission across all tabs.
//! The service configures its fixed nested executable exactly once.
use broker::ipc::{Budget, Confirm, Error, LeaseState};
use broker::pool::{Client, Pool};
use resources::{MediaType, Subresource, page};
use std::ffi::{CStr, OsStr, c_char, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;

#[cfg(test)]
mod tests;

const LOST: u32 = 10;
/// As many parts as `Channel.swift` admits.
const PARTS: u64 = 128;
const MAX_OUTPUT: usize = 8192 + page::PACKET;
static POOL: OnceLock<Pool> = OnceLock::new();

struct Document {
    client: Client<'static>,
    id: u64,
    next: u64,
    failed_cleanup: bool,
}

#[derive(Default)]
#[repr(C)]
struct ResultFields {
    status: u32,
    http_status: u16,
    media: u16,
    style_blocks: u8,
    url_length: usize,
    body_length: usize,
}

impl ResultFields {
    fn failure(error: &Error) -> Self {
        // SessionReceipt distinguishes failures that let discovery continue.
        // A single oversized part is a local omission, unlike a total limit.
        let (status, http_status) = match error {
            Error::Denied => (1, 0),
            Error::Dns => (2, 0),
            Error::Transport => (3, 0),
            Error::Protocol => (4, 0),
            Error::Certificate => (5, 0),
            Error::Missing => (6, 404),
            Error::HttpStatus(code) => (6, *code),
            Error::Policy | Error::Oversize => (7, 0),
            Error::Limit => (8, 0),
            Error::Timeout => (9, 0),
            _ => (LOST, 0),
        };
        Self {
            status,
            http_status,
            ..Self::default()
        }
    }
}

impl Document {
    fn execute(
        &mut self,
        op: u64,
        role: u8,
        name: &str,
        budget: Budget<'_>,
        output: &mut [u8],
    ) -> Result<ResultFields, Error> {
        if self.failed_cleanup || op != self.next || op > PARTS + 1 || name.is_empty() {
            return Err(Error::Stale);
        }
        let kind = match (op, role) {
            (1, 0) => None,
            (2.., 1) => Some(Subresource::Style),
            (2.., 2) => Some(Subresource::Image),
            (2.., 3) => Some(Subresource::Script),
            (2.., 4) => Some(Subresource::Code),
            (2.., 5) => Some(Subresource::Data),
            _ => return Err(Error::Malformed),
        };
        // A refusal before transmission still consumes the session operation.
        // The pipe sequence advances only on a transmitted request.
        self.next += 1;
        let reply = match kind {
            None => self.client.navigate_with(self.id, name, budget),
            Some(kind) => {
                // The first line is the request. The others say what follows.
                let mut names = name.split('\n');
                let name = names.next().unwrap_or_default();
                let later: Vec<_> = names.collect();
                self.client
                    .fetch_ahead(self.id, kind, name, &later, budget)
            }
        }?;
        let url = reply.final_url.document_key().as_bytes();
        if reply.document != self.id
            || reply.tab != self.client.id()
            || reply.role != kind
            || url.len() > 8192
            || reply.body.len() > page::PACKET
        {
            return Err(Error::Malformed);
        }
        let fields = ResultFields {
            media: match reply.media {
                MediaType::Html => 1,
                MediaType::Css => 2,
                MediaType::Png => 3,
                MediaType::Jpeg => 4,
                MediaType::Gif => 5,
                MediaType::Svg => 6,
                MediaType::Webp => 7,
                MediaType::Script => 8,
                MediaType::Json => 9,
                MediaType::Text => 10,
            },
            style_blocks: if kind.is_none() {
                self.client.style_blocks(self.id)?
            } else {
                0
            },
            url_length: url.len(),
            body_length: reply.body.len(),
            ..ResultFields::default()
        };
        let (prefix, tail) = output.split_at_mut(url.len());
        prefix.copy_from_slice(url);
        tail[..reply.body.len()].copy_from_slice(&reply.body);
        Ok(fields)
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn broker_configure(path: *const c_char, confirm: Option<Confirm>) -> bool {
    // No check means no pool. Nothing here can start an unconfirmed child.
    let (false, Some(confirm)) = (path.is_null(), confirm) else {
        return false;
    };
    // SAFETY: The Swift service borrows its NUL-terminated bundle path
    // through this call. Pool copies it and no peer chooses the path.
    let bytes = unsafe { CStr::from_ptr(path) }.to_bytes();
    Pool::confirmed(Path::new(OsStr::from_bytes(bytes)), confirm)
        .is_ok_and(|pool| POOL.set(pool).is_ok())
}

#[unsafe(no_mangle)]
extern "C" fn broker_document(tab: u64, document: u64) -> *mut Document {
    let Some(client) = POOL
        .get()
        .and_then(|pool| pool.client(tab).ok())
        .filter(|_| document != 0)
    else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(Document {
        client,
        id: document,
        next: 1,
        failed_cleanup: false,
    }))
}

#[unsafe(no_mangle)]
unsafe extern "C" fn broker_exchange(
    owner: *mut Document,
    operation: u64,
    role: u8,
    name: *const u8,
    length: usize,
    output: *mut u8,
    poll: extern "C" fn(*mut c_void, bool) -> i32,
    context: *mut c_void,
) -> ResultFields {
    let lost = ResultFields::failure(&Error::Malformed);
    if owner.is_null() || name.is_null() || output.is_null() || !(1..=8192).contains(&length) {
        return lost;
    }
    // SAFETY: Bridge.h requires one live, exclusive handle on its serial
    // queue, a read-only name and a disjoint initialized MAX_OUTPUT buffer.
    // Swift holds all three through the call and poll cannot reenter Rust.
    let (doc, input, bytes) = unsafe {
        (
            &mut *owner,
            std::slice::from_raw_parts(name, length),
            std::slice::from_raw_parts_mut(output, MAX_OUTPUT),
        )
    };
    let Ok(text) = std::str::from_utf8(input) else {
        return lost;
    };
    // A part is one line. Lines that announce others pass the same limit.
    if role != 0 && text.split('\n').any(|name| name.len() > page::NAME) {
        return lost;
    }
    let stop = AtomicBool::new(false);
    let check = |partial| match poll(context, partial) {
        0 => LeaseState::Live,
        1 => LeaseState::Stopped,
        2 => LeaseState::Expired,
        _ => LeaseState::Invalid,
    };
    let budget = Budget::leased_public(&stop, &check);
    doc.execute(operation, role, text, budget, bytes)
        .unwrap_or_else(|error| {
            // A refused image retires the service like an uncertain end.
            doc.failed_cleanup |= matches!(error, Error::Cleanup { .. } | Error::Untrusted);
            ResultFields::failure(&error)
        })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn broker_release(owner: *mut Document) -> bool {
    if owner.is_null() {
        return false;
    }
    // SAFETY: The serial owner clears its sole handle before this call.
    // Even a failed close consumes ownership and can quarantine the slot.
    let mut doc = unsafe { Box::from_raw(owner) };
    doc.client.close().is_ok() && !doc.failed_cleanup
}

#[cfg(launch_counts)]
#[repr(C)]
struct Counts {
    started: u32,
    gone: u32,
    most: u32,
}

/// Only the counted composition compiles this, with the matching feature.
#[cfg(launch_counts)]
#[unsafe(no_mangle)]
extern "C" fn broker_counts() -> Counts {
    let [started, gone, most] = broker::ipc::counts::read();
    Counts {
        started,
        gone,
        most,
    }
}
