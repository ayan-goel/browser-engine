//! Test-only ABI from Study.h. Only the service knows the executable path.
use broker::ipc::{Delivery, Error, Tab};
use resources::{MediaType, Subresource};
use std::ffi::{CStr, OsStr, c_char};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::AtomicBool;

// Match the fixed owner accepted by the signed Swift service. The page
// study carries the launcher's tab through the private broker pipes too.
const TAB: u64 = if cfg!(page_study) { 2 } else { 7 };

#[repr(C)]
struct StudyReply {
    status: i32,
    url_size: usize,
    body_size: usize,
    url: [u8; 64],
    body: [u8; 2048],
}

impl StudyReply {
    fn empty(status: i32) -> Self {
        Self {
            status,
            url_size: 0,
            body_size: 0,
            url: [0; 64],
            body: [0; 2048],
        }
    }

    fn receipt(delivery: Delivery) -> Result<Self, Error> {
        let status = match delivery.media {
            MediaType::Html => 1,
            MediaType::Css => 2,
            MediaType::Png => 8,
            MediaType::Jpeg => 9,
            MediaType::Gif => 10,
        };
        // Keep the XPC copy smaller than the general v2 pipe budget.
        // All five fixtures fit. Never truncate a larger delivery.
        let url = delivery.final_url.as_str().as_bytes();
        let mut reply = Self::empty(status);
        if url.len() > reply.url.len() || delivery.body.len() > reply.body.len() {
            return Err(Error::Limit);
        }
        reply.url_size = url.len();
        reply.body_size = delivery.body.len();
        reply.url[..reply.url_size].copy_from_slice(url);
        reply.body[..reply.body_size].copy_from_slice(&delivery.body);
        Ok(reply)
    }
}

fn request(tab: &mut Tab, document: u64, action: i32) -> Result<Delivery, Error> {
    let stop = AtomicBool::new(action == 6);
    // Only the Action values from BrokerStudy.swift have destinations. The
    // cancellation and oversize cases never take bytes from the caller.
    match action {
        1 => tab.navigate(document, "https://fixture.test/old/start#sample", &stop),
        2 | 6 => tab.fetch(document, Subresource::Style, "./color.css", &stop),
        3 => tab.fetch(document, Subresource::Image, "absent.png", &stop),
        4 => tab.fetch(document, Subresource::Style, "https://other.test/x", &stop),
        5 => tab.fetch(document, Subresource::Image, "cancel.png", &stop),
        7 => tab.navigate(document, "https://fixture.test/wrong-cert", &stop),
        8 => tab.fetch(document, Subresource::Style, &"a".repeat(257), &stop),
        9 => tab.fetch(document, Subresource::Image, "pattern.png", &stop),
        10 => tab.fetch(document, Subresource::Image, "pattern.jpg", &stop),
        11 => tab.fetch(document, Subresource::Image, "pattern.gif", &stop),
        _ => Err(Error::Malformed),
    }
}

// SAFETY: Study.h declares these unique exports only in the service. Its
// caller supplies a live NUL-terminated path until Tab copies it.
#[unsafe(no_mangle)]
unsafe extern "C" fn study_open(executable: *const c_char, owner: u64) -> *mut Tab {
    // A mixed build could otherwise label tab 2 deliveries as tab 7 in XPC.
    if owner != TAB {
        return std::ptr::null_mut();
    }
    // SAFETY: Swift holds the borrowed file system representation for this call.
    let bytes = unsafe { CStr::from_ptr(executable) }.to_bytes();
    Tab::new(TAB, Path::new(OsStr::from_bytes(bytes)))
        .map(|tab| Box::into_raw(Box::new(tab)))
        .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
unsafe extern "C" fn study_exchange(tab: *mut Tab, document: u64, action: i32) -> StudyReply {
    // SAFETY: Only one connection owns this study_open result. Calls and
    // invalidation are serialized, and no borrow escapes this function.
    let tab = unsafe { &mut *tab };
    let result = request(tab, document, action).and_then(|delivery| {
        // The pipe may already have accepted a result that cannot cross
        // this smaller boundary. Retire it before returning the refusal.
        let reply = StudyReply::receipt(delivery);
        if reply.is_err() {
            tab.close()?;
        }
        reply
    });
    match result {
        Ok(reply) => reply,
        Err(error) => StudyReply::empty(match error {
            Error::Missing => 404,
            Error::Denied => 3,
            Error::Stale => 4,
            Error::Cancelled => 5,
            Error::Certificate => 6,
            Error::Limit => 7,
            _ => 0,
        }),
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn study_close(tab: *mut Tab) {
    // SAFETY: The connection hands back its sole study_open result exactly
    // once after the final exchange. Dropping Tab also reaps any child.
    drop(unsafe { Box::from_raw(tab) });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(url_size: usize, body_size: usize) -> Result<StudyReply, Error> {
        let origin = "https://fixture.test/";
        let url = format!("{origin}{}", "x".repeat(url_size - origin.len()));
        StudyReply::receipt(Delivery {
            tab: TAB,
            document: 1,
            sequence: 1,
            role: None,
            final_url: resources::Url::parse(&url).unwrap(),
            media: MediaType::Html,
            body: vec![42; body_size],
        })
    }

    #[test]
    fn mixed_study_builds_cannot_open_a_tab() {
        let other = if cfg!(page_study) { 7 } else { 2 };
        // SAFETY: The static NUL-terminated path is live for the entire call.
        let tab = unsafe { study_open(c"/Controlled".as_ptr(), other) };
        assert!(tab.is_null());
    }

    #[test]
    fn bounded_copies_are_complete_or_refused() {
        for url in 63..=65 {
            for body in 2047..=2049 {
                let result = sample(url, body);
                if url > 64 || body > 2048 {
                    assert!(matches!(result, Err(Error::Limit)));
                } else {
                    let reply = result.unwrap();
                    assert_eq!((reply.url_size, reply.body_size), (url, body));
                    assert_eq!(reply.url[url - 1], b'x');
                    assert_eq!(reply.body[..body], vec![42; body]);
                }
            }
        }
    }
}
