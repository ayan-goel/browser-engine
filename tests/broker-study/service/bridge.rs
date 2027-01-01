//! Test-only ABI from Study.h. Only the service knows the executable path.
use broker::ipc::{Budget, Delivery, Error, LeaseState, Tab};
use resources::{MediaType, Subresource};
use std::ffi::{CStr, OsStr, c_char, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::AtomicBool;

// Match the fixed owner accepted by the signed Swift service. The page
// study carries the launcher's tab through the private broker pipes too.
const TAB: u64 = if cfg!(page_study) { 2 } else { 7 };

struct StudyTab {
    tab: Tab,
    cleanup_failed: bool,
}

type Poll = extern "C" fn(*mut c_void, bool) -> i32;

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
            // This study serves no public page, so none of these can arrive.
            MediaType::Svg
            | MediaType::Webp
            | MediaType::Script
            | MediaType::Json
            | MediaType::Text => return Err(Error::Malformed),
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

fn request(
    tab: &mut Tab,
    document: u64,
    action: i32,
    budget: Budget<'_>,
) -> Result<Delivery, Error> {
    // Only the Action values from BrokerStudy.swift have destinations. The
    // cancellation and oversize cases never take bytes from the caller.
    match action {
        1 => tab.navigate_with(document, "https://fixture.test/old/start#sample", budget),
        2 | 6 => tab.fetch_with(document, Subresource::Style, "./color.css", budget),
        3 => tab.fetch_with(document, Subresource::Image, "absent.png", budget),
        4 => tab.fetch_with(document, Subresource::Style, "https://other.test/x", budget),
        5 => tab.fetch_with(document, Subresource::Image, "cancel.png", budget),
        7 => tab.navigate_with(document, "https://fixture.test/wrong-cert", budget),
        8 => tab.fetch_with(document, Subresource::Style, &"a".repeat(257), budget),
        9 => tab.fetch_with(document, Subresource::Image, "pattern.png", budget),
        10 => tab.fetch_with(document, Subresource::Image, "pattern.jpg", budget),
        11 => tab.fetch_with(document, Subresource::Image, "pattern.gif", budget),
        #[cfg(not(page_study))]
        12 => tab.fetch_with(document, Subresource::Image, "held.png", budget),
        _ => Err(Error::Malformed),
    }
}

// SAFETY: Study.h declares these unique exports only in the service. Its
// caller supplies a live NUL-terminated path until Tab copies it.
#[unsafe(no_mangle)]
unsafe extern "C" fn study_open(executable: *const c_char, owner: u64) -> *mut StudyTab {
    // A mixed build could otherwise label tab 2 deliveries as tab 7 in XPC.
    if owner != TAB {
        return std::ptr::null_mut();
    }
    // SAFETY: Swift holds the borrowed file system representation for this call.
    let bytes = unsafe { CStr::from_ptr(executable) }.to_bytes();
    Tab::new(TAB, Path::new(OsStr::from_bytes(bytes)))
        .map(|tab| {
            Box::into_raw(Box::new(StudyTab {
                tab,
                cleanup_failed: false,
            }))
        })
        .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
unsafe extern "C" fn study_exchange(
    owner: *mut StudyTab,
    document: u64,
    action: i32,
    poll: Poll,
    context: *mut c_void,
) -> StudyReply {
    // SAFETY: Only one connection owns this study_open result. Calls and
    // invalidation are serialized. The borrowed poll context stays live
    // throughout the call and its callback cannot reenter this owner.
    let owner = unsafe { &mut *owner };
    if owner.cleanup_failed {
        return StudyReply::empty(-3);
    }
    let tab = &mut owner.tab;
    let stop = AtomicBool::new(action == 6);
    let caller = |partial| match poll(context, partial) {
        0 => LeaseState::Live,
        1 => LeaseState::Stopped,
        2 => LeaseState::Expired,
        _ => LeaseState::Invalid,
    };
    let result =
        request(tab, document, action, Budget::leased(&stop, &caller)).and_then(|delivery| {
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
        Err(Error::Cleanup { .. }) => {
            // An abnormal terminal status can consume the only wait right.
            // A subsequent no-op close must never erase this failure.
            owner.cleanup_failed = true;
            StudyReply::empty(-3)
        }
        Err(error) => StudyReply::empty(match error {
            Error::Missing => 404,
            Error::Denied => 3,
            Error::Stale => 4,
            Error::Cancelled => 5,
            Error::Certificate => 6,
            Error::Limit => 7,
            Error::Timeout => -4,
            _ => 0,
        }),
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn study_close(tab: *mut StudyTab) -> bool {
    // SAFETY: The connection hands back its sole study_open result exactly
    // once after the final exchange. Drop can retry but cannot certify it.
    let mut owner = unsafe { Box::from_raw(tab) };
    owner.tab.close().is_ok() && !owner.cleanup_failed
}

#[cfg(test)]
mod tests;
