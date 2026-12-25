mod reply;
#[cfg(test)]
mod tests;

use super::{Change, Error, MAX_TABS, Mode, Snapshot, Store, position};
use reply::{Owned, Reply};
use std::path::Path;
use std::{slice, str};

#[repr(C)]
pub struct Request {
    version: u32,
    mode: u32,
    action: u32,
    expected: u64,
    directory: Bytes,
    fields: *const Bytes,
    count: usize,
}

#[repr(C)]
pub struct Bytes {
    data: *const u8,
    length: usize,
}

impl From<&str> for Bytes {
    fn from(text: &str) -> Self {
        Self {
            data: text.as_ptr(),
            length: text.len(),
        }
    }
}

impl Bytes {
    unsafe fn read(&self, limit: usize) -> Result<&str, Error> {
        if self.length > limit {
            return Err(Error::Limit);
        }
        if self.length == 0 {
            return Ok("");
        }
        if self.data.is_null() {
            return Err(Error::Invalid);
        }
        // SAFETY: ProfileRequest borrows this nonempty byte range for the
        // entire call. Check UTF-8 and reject embedded NULs before dispatch.
        let raw = unsafe { slice::from_raw_parts(self.data, self.length) };
        if raw.contains(&0) {
            return Err(Error::Invalid);
        }
        str::from_utf8(raw).map_err(|_| Error::Invalid)
    }
}

/// # Safety
/// Borrow a live, idle main-thread reader or null and a readable key
/// until return. Never retain a page on a stale or invalid query.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn profile_can_keep_closed(
    reader: *const crate::bridge::Session,
    generation: u64,
    key: Bytes,
) -> bool {
    // SAFETY: The shell owns the reader and key throughout this synchronous
    // query. Only the membership decision leaves the reader.
    let (reader, key) = unsafe { (reader.as_ref(), key.read(128)) };
    match (reader, key.and_then(super::fixture)) {
        (Some(reader), Ok(key)) => reader.can_keep_closed(generation, key),
        _ => false,
    }
}

/// # Safety
/// Pass null or a live Profile.h request with readable, immutable input
/// ranges for this call. The trusted shell supplies mode and app directory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn profile_run(request: *const Request) -> *const Reply {
    // SAFETY: Input ownership stays with the caller until dispatch returns.
    let result = unsafe { dispatch(request) };
    let owned = result.unwrap_or_else(Owned::failure);
    Box::into_raw(Box::new(owned)).cast()
}

/// # Safety
/// Pass null or an unreleased profile_run reply after the last row borrow.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn profile_release(reply: *const Reply) {
    if !reply.is_null() {
        // SAFETY: The reply is the first field of the repr(C) Owned box.
        drop(unsafe { Box::from_raw(reply.cast_mut().cast::<Owned>()) });
    }
}

unsafe fn dispatch(request: *const Request) -> Result<Owned, Error> {
    // SAFETY: The shell retains the aligned request through this call.
    let req = unsafe { request.as_ref() }.ok_or(Error::Invalid)?;
    if req.version != 1 {
        return Err(Error::Version);
    }
    match req.mode {
        1 => (),
        2 => return Err(Error::Private),
        _ => return Err(Error::Invalid),
    }
    if req.count > MAX_TABS {
        return Err(Error::Limit);
    }
    let fields = match req.count {
        0 => &[][..],
        _ if req.fields.is_null() => return Err(Error::Invalid),
        // SAFETY: The array remains live under the same request contract.
        _ => unsafe { slice::from_raw_parts(req.fields, req.count) },
    };
    // SAFETY: All string buffers are borrowed only for this dispatch. Bound
    // the app path separately from short query, name and fixture arguments.
    let (root, args) = unsafe {
        let root = req.directory.read(4096)?;
        let args = fields
            .iter()
            .map(|x| x.read(128))
            .collect::<Result<Vec<_>, _>>()?;
        (root, args)
    };
    run(Path::new(root), req.action, req.expected, &args)
}

fn run(root: &Path, action: u32, expected: u64, args: &[&str]) -> Result<Owned, Error> {
    use Change::*;
    let change = match (action, args) {
        (0, []) => None,
        (1, []) => Some(RecordHistory(true)),
        (2, []) => Some(RecordHistory(false)),
        (3, [url]) => Some(Visit(url)),
        (4, [url]) => Some(ConfirmBookmark(url)),
        (5, [url, name]) => Some(Rename(url, name)),
        (6, [url]) => Some(Remove(url)),
        (7, []) => Some(Restore(true)),
        (8, []) => Some(Restore(false)),
        (9, keys) => Some(SaveTabs(keys)),
        (10, []) => Some(ClearHistory),
        (11, []) => Some(ClearPreferences),
        (12, [_]) => None,
        (13, [url]) => Some(RemoveVisit(url)),
        (14, [url, value]) => Some(Position(url, position::parse(value)?)),
        _ => return Err(Error::Invalid),
    };
    let mut store = Store::open(root, Mode::Normal)?;
    let snapshot = match change {
        Some(edit) => store.edit(expected, edit)?,
        None => store.load()?,
    };
    Owned::success(
        snapshot,
        if action == 12 {
            args.first().copied()
        } else {
            None
        },
    )
}
