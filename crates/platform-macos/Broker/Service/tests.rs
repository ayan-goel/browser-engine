use super::*;

extern "C" fn live(_: *mut c_void, _: bool) -> i32 {
    0
}

extern "C" fn confirm(pid: i32) -> bool {
    pid > 0
}

#[test]
fn bridge_requires_an_exact_operation_and_releases_once() {
    let path = std::env::var("CONTROLLED_CHILD").unwrap();
    let executable = std::ffi::CString::new(path).unwrap();
    // SAFETY: Each handle has one serial owner. The executable string and
    // output allocation outlive each call, and the poll ignores its context.
    unsafe {
        assert!(!broker_configure(executable.as_ptr(), None));
        assert!(!broker_configure(std::ptr::null(), Some(confirm)));
        assert!(broker_configure(executable.as_ptr(), Some(confirm)));
        assert!(!broker_configure(executable.as_ptr(), Some(confirm)));
        assert!(broker_document(0, 1).is_null());
        let doc = broker_document(1, 2);
        assert!(!doc.is_null());
        let mut output = vec![0; MAX_OUTPUT];
        let mut call = |op, role, name: &str| {
            broker_exchange(
                doc,
                op,
                role,
                name.as_ptr(),
                name.len(),
                output.as_mut_ptr(),
                live,
                std::ptr::null_mut(),
            )
        };
        let page = "https://fixture.test/csp";
        assert_eq!(call(2, 0, page).status, LOST);
        assert_eq!(call(1, 1, "x").status, LOST);
        let result = call(1, 0, page);
        assert_eq!(
            (result.status, result.media, result.style_blocks),
            (0, 1, 3)
        );
        assert_eq!((result.url_length, result.body_length), (page.len(), 1));
        assert_eq!(call(1, 0, page).status, LOST);
        assert_eq!(call(2, 1, "color.css").status, 7);
        assert_eq!(call(3, 2, &"x".repeat(2049)).status, LOST);
        assert_eq!(call(3, 2, "pattern.png").status, 7);
        assert_eq!(&output[..page.len()], page.as_bytes());
        assert!(broker_release(doc));
    }
}

#[test]
fn no_failure_exposes_bytes_or_weakens_terminal_errors() {
    for (error, expected) in [
        (Error::Missing, 6),
        (Error::Dns, 2),
        (Error::Oversize, 7),
        (Error::Limit, 8),
        (Error::Malformed, LOST),
        (Error::Timeout, 9),
    ] {
        let result = ResultFields::failure(&error);
        assert_eq!(result.status, expected);
        assert_eq!(result.body_length + result.url_length, 0);
    }
}
