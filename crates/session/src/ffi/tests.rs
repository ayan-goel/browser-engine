use super::*;
use std::mem::{offset_of, size_of};
use std::process::Command;

/// The header is written by hand. Compile the same numbers into C so a field
/// moved on one side cannot silently shift the other.
#[test]
fn c_and_rust_agree_on_both_records() {
    let checks = [
        format!("sizeof(SessionEffect) == {}", size_of::<Record>()),
        format!("sizeof(SessionReceipt) == {}", size_of::<Receipt>()),
        format!(
            "offsetof(SessionEffect, kind) == {}",
            offset_of!(Record, kind)
        ),
        format!(
            "offsetof(SessionEffect, data_length) == {}",
            offset_of!(Record, data_length)
        ),
        format!(
            "offsetof(SessionEffect, http_status) == {}",
            offset_of!(Record, http_status)
        ),
        format!(
            "offsetof(SessionEffect, mode) == {}",
            offset_of!(Record, mode)
        ),
        format!(
            "offsetof(SessionEffect, can_go_forward) == {}",
            offset_of!(Record, can_go_forward)
        ),
        format!(
            "offsetof(SessionReceipt, media) == {}",
            offset_of!(Receipt, media)
        ),
        format!(
            "offsetof(SessionReceipt, body) == {}",
            offset_of!(Receipt, body)
        ),
    ]
    .map(|check| format!("_Static_assert({check}, \"layout\");\n"))
    .concat();
    let source = std::env::temp_dir().join(format!("session-abi-{}.c", std::process::id()));
    std::fs::write(&source, format!("#include \"session.h\"\n{checks}")).unwrap();
    let output = Command::new("cc")
        .args([
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-fsyntax-only",
            "-I",
        ])
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg(&source)
        .output();
    std::fs::remove_file(&source).unwrap();
    let output = output.unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

struct Owner(*mut Session);

impl Drop for Owner {
    fn drop(&mut self) {
        // SAFETY: Each test creates one session and frees it here.
        unsafe { session_free(self.0) };
    }
}

fn open() -> Owner {
    let launcher = session_launcher_new(40);
    // SAFETY: The session keeps the count alive after the handle is freed.
    unsafe {
        let session = session_new(1, 320, 240, launcher);
        session_launcher_free(launcher);
        assert!(!session.is_null());
        Owner(session)
    }
}

#[test]
fn an_event_waits_for_the_previous_effects_and_copies_are_whole() {
    let tab = open();
    let url = b"https://fixture.test/page?private#part";
    let mut effect = Record::default();
    let mut text = [0x55; 64];
    // SAFETY: Statics, locals and one exclusively used session.
    unsafe {
        assert_eq!(session_navigate(tab.0, url.as_ptr(), url.len()), ACCEPTED);
        assert_eq!(session_command(tab.0, 5, 0), BUSY);
        assert!(session_next(tab.0, &mut effect));
        assert_eq!((effect.kind, effect.operation), (1, 1));
        let length = effect.text_length as usize;
        assert_eq!(session_copy(tab.0, 1, text.as_mut_ptr(), length - 1), 0);
        assert_eq!(text, [0x55; 64]);
        assert_eq!(session_copy(tab.0, 1, text.as_mut_ptr(), length), length);
        assert_eq!(&text[..length], b"https://fixture.test/page?private");
        let document = effect.document;
        assert!(!session_next(tab.0, &mut effect));
        assert_eq!(session_command(tab.0, 5, 0), ACCEPTED);
        assert!(session_next(tab.0, &mut effect));
        assert_eq!((effect.kind, effect.document), (10, document));
    }
}

#[test]
fn unreadable_replies_fail_the_operation_instead_of_stranding_it() {
    let tab = open();
    let url = b"https://fixture.test/page";
    let mut effect = Record::default();
    let mut receipt = Receipt {
        document: 0,
        operation: 1,
        status: 0,
        http_status: 0,
        media: 1,
        url: url.as_ptr(),
        url_length: url.len(),
        body: std::ptr::null(),
        body_length: 4,
    };
    // SAFETY: Statics, locals and one exclusively used session. The null
    // body is refused before it could be read.
    unsafe {
        assert_eq!(session_navigate(tab.0, url.as_ptr(), url.len()), ACCEPTED);
        assert!(session_next(tab.0, &mut effect));
        receipt.document = effect.document;
        assert_eq!(session_broker(tab.0, &receipt), ACCEPTED);
        assert!(session_next(tab.0, &mut effect) && effect.kind == 10);
        assert!(session_next(tab.0, &mut effect));
        assert_eq!((effect.kind, effect.reason), (11, 10));

        assert_eq!(session_command(tab.0, 4, effect.retry), ACCEPTED);
        assert!(session_next(tab.0, &mut effect) && effect.kind == 1);
        receipt.document = effect.document;
        receipt.body = b"<p>x".as_ptr();
        assert_eq!(session_broker(tab.0, &receipt), ACCEPTED);
        assert!(session_next(tab.0, &mut effect));
        // The launcher count continues after the number given to it.
        assert_eq!((effect.kind, effect.operation, effect.mode), (2, 41, 1));
        let (document, operation) = (effect.document, effect.operation);
        let junk = [0u8; 32];
        assert_eq!(
            session_render(tab.0, document, operation + 1, 0, junk.as_ptr(), 32),
            ACCEPTED
        );
        assert!(!session_next(tab.0, &mut effect));
        assert_eq!(
            session_render(tab.0, document, operation, 0, junk.as_ptr(), 32),
            ACCEPTED
        );
        assert!(session_next(tab.0, &mut effect) && effect.kind == 10);
        assert!(session_next(tab.0, &mut effect));
        assert_eq!((effect.kind, effect.reason), (11, 8));
    }
}

#[test]
fn invalid_arguments_are_refused_without_effects() {
    let tab = open();
    let long = [b'a'; 8193];
    let mut effect = Record::default();
    // SAFETY: Null handles and pointers are part of each function's contract.
    unsafe {
        assert!(session_new(1, 320, 240, std::ptr::null()).is_null());
        let launcher = session_launcher_new(0);
        for (id, width, height) in [(0, 1, 1), (1, 0, 1), (1, 1, 2049)] {
            assert!(session_new(id, width, height, launcher).is_null());
        }
        assert_eq!(session_launcher_next(launcher), 1);
        session_launcher_free(launcher);
        assert_eq!(session_command(tab.0, 7, 0), INVALID);
        assert_eq!(session_resize(tab.0, 0, 5), INVALID);
        assert_eq!(session_command(std::ptr::null_mut(), 5, 0), INVALID);
        assert_eq!(session_broker(tab.0, std::ptr::null()), INVALID);
        assert!(!session_next(tab.0, &mut effect));
        assert_eq!(session_navigate(tab.0, long.as_ptr(), long.len()), ACCEPTED);
        assert!(session_next(tab.0, &mut effect));
        assert_eq!((effect.kind, effect.reason, effect.text_length), (11, 1, 0));
    }
}
