//! The C view borrows immutable heap buffers. Moving their owners into
//! the final box preserves every address, including the decoded RGBA.
use crate::{Error, PageFrame, References, Window};
use std::ffi::{CString, c_char};
use std::ptr;

#[repr(C)]
pub(super) struct Hit {
    left: u16,
    top: u16,
    right: u16,
    bottom: u16,
    target: *const c_char,
}

#[repr(C)]
pub(super) struct Frame {
    window: Window,
    content_height: u32,
    title: *const c_char,
    rgba: *const u8,
    rgba_count: usize,
    hits: *const Hit,
    hit_count: usize,
}

#[repr(C)]
pub(super) struct Names {
    names: *const *const c_char,
    count: usize,
}

// INVARIANT: The public view starts at byte zero so its pointer also
// identifies the allocation. Freeing never consults any C field.
#[repr(C)]
pub(super) struct Owned<T, S> {
    view: T,
    storage: S,
}

pub(super) type FrameOwner = Owned<Frame, (CString, Vec<u8>, Vec<Hit>, Vec<CString>)>;
pub(super) type NamesOwner = Owned<Names, (Vec<CString>, Vec<*const c_char>)>;

fn string(value: String) -> Result<CString, Error> {
    CString::new(value).map_err(|_| Error::Malformed)
}

fn array<T>(values: &[T]) -> *const T {
    if values.is_empty() {
        ptr::null()
    } else {
        values.as_ptr()
    }
}

impl FrameOwner {
    pub(super) fn frame(frame: PageFrame) -> Result<Self, Error> {
        let title = string(frame.title)?;
        let mut targets = Vec::new();
        let mut hits = Vec::with_capacity(frame.hits.len());
        for hit in frame.hits {
            let mut target = ptr::null();
            if let Some(value) = hit.target {
                let value = string(value)?;
                target = value.as_ptr();
                targets.push(value);
            }
            hits.push(Hit {
                left: hit.left,
                top: hit.top,
                right: hit.right,
                bottom: hit.bottom,
                target,
            });
        }
        Ok(Self {
            view: Frame {
                window: frame.window,
                content_height: frame.content_height,
                title: title.as_ptr(),
                rgba: frame.rgba.as_ptr(),
                rgba_count: frame.rgba.len(),
                hits: array(&hits),
                hit_count: hits.len(),
            },
            storage: (title, frame.rgba, hits, targets),
        })
    }
}

impl NamesOwner {
    pub(super) fn names(list: References) -> Result<Self, Error> {
        let values = list
            .names
            .into_iter()
            .map(string)
            .collect::<Result<Vec<_>, _>>()?;
        let names: Vec<_> = values.iter().map(|value| value.as_ptr()).collect();
        Ok(Self {
            view: Names {
                names: array(&names),
                count: names.len(),
            },
            storage: (values, names),
        })
    }
}
