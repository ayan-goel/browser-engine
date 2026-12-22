use super::*;

extern "C" fn live(_: *mut std::ffi::c_void, _: bool) -> i32 {
    0
}

#[test]
fn unexpected_exit_cannot_be_acknowledged_on_close() {
    // A nonzero exit is terminal but cannot certify a successful cleanup.
    // The later close must preserve the failure after wait rights are gone.
    // SAFETY: The fixed executable path is live, the callback needs no
    // context and the sole handle is consumed once on this thread.
    unsafe {
        let tab = study_open(c"/usr/bin/false".as_ptr(), TAB);
        assert!(!tab.is_null());
        let receipt = study_exchange(tab, 1, 1, live, std::ptr::null_mut());
        assert_eq!(receipt.status, -3);
        assert_eq!((receipt.url_size, receipt.body_size), (0, 0));
        let followup = study_exchange(tab, 2, 1, live, std::ptr::null_mut());
        assert_eq!(followup.status, -3);
        assert!(!study_close(tab));
    }
}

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
