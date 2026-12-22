//! Private ABI for the signed study. No Rust address outlives the test driver.
// A single static archive avoids linking two copies of the Rust runtime
// when the signed shell also consumes its ordinary reader entry points.
#[cfg(page_shell)]
extern crate browser;
mod flow;
use flow::Page;
use std::slice;

#[unsafe(no_mangle)]
extern "C" fn page_new() -> *mut Page {
    Box::into_raw(Box::<Page>::default())
}

#[unsafe(no_mangle)]
unsafe extern "C" fn page_free(page: *mut Page) {
    // SAFETY: The serial client releases its sole page_new result after
    // all synchronous calls finish, including on a failed exchange.
    drop(unsafe { Box::from_raw(page) });
}

unsafe fn input<'a>(bytes: *const u8, length: usize) -> &'a [u8] {
    if length == 0 {
        return &[];
    }
    // SAFETY: The caller provides a Swift Data borrow of exactly this
    // length. Empty Data need not provide a non-null base pointer.
    unsafe { slice::from_raw_parts(bytes, length) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn page_step(
    page: *mut Page,
    action: i32,
    status: i32,
    url: *const u8,
    size: usize,
    body: *const u8,
    count: usize,
) -> i32 {
    // SAFETY: Only the owner calls this function. Its Data borrows are
    // immutable and live for the call and cannot alias Rust's Page.
    let page = unsafe { &mut *page };
    if size > 64 || count > (16 << 20) + (64 << 10) + 36 {
        // An invalid envelope retires the attempt before borrowing its bytes.
        page.retire();
        return i32::MIN;
    }
    // SAFETY: See the client contract above. No borrowed data is retained.
    let (url, body) = unsafe { (input(url, size), input(body, count)) };
    page.advance(action, status, url, body).unwrap_or(i32::MIN)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn page_packet(page: *const Page, output: *mut u8, capacity: usize) -> usize {
    // SAFETY: The client owns a live page and a separate, exclusively
    // writable buffer for this call. Never return a partial packet.
    let packet = unsafe { &(*page).packet };
    if packet.is_empty() || packet.len() > capacity || output.is_null() {
        return 0;
    }
    // SAFETY: The complete packet fits the independently allocated buffer.
    unsafe { std::ptr::copy_nonoverlapping(packet.as_ptr(), output, packet.len()) };
    packet.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_destination_never_receives_a_partial_request() {
        let url = b"https://fixture.test/color.html";
        let body = include_bytes!("../fixtures/color.html");
        let page = page_new();
        let mut storage = [0x55; 8192];
        // SAFETY: One exclusive page, immutable statics and a distinct
        // output allocation remain live through each synchronous call.
        unsafe {
            assert_eq!(
                page_step(
                    page,
                    1,
                    1,
                    url.as_ptr(),
                    url.len(),
                    body.as_ptr(),
                    body.len()
                ),
                -1
            );
            assert_eq!(page_packet(page, storage.as_mut_ptr(), 128), 0);
            assert!(storage.iter().all(|byte| *byte == 0x55));
            let n = page_packet(page, storage.as_mut_ptr(), storage.len());
            assert_eq!(n, body.len() + 38);
            assert_eq!(&storage[38..n], body);
            page_free(page);
        }
    }
}

#[repr(C)]
struct PageDisplay {
    url: *const u8,
    url_len: usize,
    rgba: *const u8,
    rgba_len: usize,
    width: u16,
    height: u16,
    painted_bottom: u16,
    link_top: u16,
    link_bottom: u16,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn page_display(page: *const Page, output: *mut PageDisplay) -> bool {
    // SAFETY: The serial client holds the live owner and a separate writable
    // slot. Both returned slices expire on the next step or page_free.
    let (Some(owner), Some(out)) = (unsafe { (page.as_ref(), output.as_mut()) }) else {
        return false;
    };
    let Some((address, frame)) = owner.display() else {
        return false;
    };
    // The comparison viewport includes blank padding. For this fixture
    // the root fill spans the full document. Retain the last painted edge
    // so scrolling cannot move the entire article above the viewport.
    let Some(bottom) = frame.hits.iter().map(|hit| hit.bottom).max() else {
        return false;
    };
    let Some(link) = frame
        .hits
        .iter()
        .find(|hit| hit.target.as_deref() == Some("index.html#navigation"))
    else {
        return false;
    };
    *out = PageDisplay {
        url: address.as_str().as_ptr(),
        url_len: address.as_str().len(),
        rgba: frame.rgba.as_ptr(),
        rgba_len: frame.rgba.len(),
        width: frame.width,
        height: frame.height,
        painted_bottom: bottom,
        link_top: link.top,
        link_bottom: link.bottom,
    };
    true
}
