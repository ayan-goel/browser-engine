use super::*;
use std::mem::{offset_of, size_of};
use std::process::Command;

/// The header is written by hand. Compile the same numbers into C so a field
/// moved on one side cannot silently shift the other.
#[test]
fn c_and_rust_agree_on_both_records() {
    // Keep explicit offsets for the 64-bit caller even if both definitions
    // are edited together. A layout change requires rebuilding every peer.
    macro_rules! layout {
        ($rust:ty, $c:ident, $size:literal, $($field:ident = $offset:literal),+ $(,)?) => {{
            assert_eq!(size_of::<$rust>(), $size);
            let mut checks = format!("_Static_assert(sizeof({}) == {}, \"size\");\n", stringify!($c), $size);
            $(
                assert_eq!(offset_of!($rust, $field), $offset);
                checks.push_str(&format!(
                    "_Static_assert(offsetof({}, {}) == {}, \"offset\");\n",
                    stringify!($c), stringify!($field), $offset,
                ));
            )+
            checks
        }};
    }
    let receipt = layout!(
        Receipt,
        SessionReceipt,
        64,
        document = 0,
        operation = 8,
        status = 16,
        http_status = 20,
        media = 22,
        url = 24,
        url_length = 32,
        body = 40,
        body_length = 48,
        style_blocks = 56,
    );
    let effect = layout!(
        Record,
        SessionEffect,
        72,
        document = 0,
        operation = 8,
        retry = 16,
        kind = 24,
        reason = 28,
        offset = 32,
        scroll = 36,
        content_height = 40,
        text_length = 44,
        title_length = 48,
        data_length = 52,
        width = 56,
        height = 58,
        http_status = 60,
        role = 62,
        mode = 63,
        can_go_back = 64,
        can_go_forward = 65,
        left = 68,
    );
    let source = std::env::temp_dir().join(format!("session-abi-{}.c", std::process::id()));
    std::fs::write(
        &source,
        format!("#include \"session.h\"\n{receipt}{effect}"),
    )
    .unwrap();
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
        style_blocks: 0,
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
        assert_eq!((effect.width, effect.height, effect.offset), (320, 240, 0));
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

#[test]
fn an_unbound_editor_never_receives_an_origin_or_opens_a_request() {
    let tab = open();
    let mut recipient = [0x55; 300];
    let mut record = Record::default();
    let value = b"sample";
    // SAFETY: One owned session, fixed buffers and null sentinel inputs.
    unsafe {
        assert_eq!(
            session_recipient(tab.0, 1, 1, 0, 0, recipient.as_mut_ptr(), recipient.len()),
            0
        );
        assert_eq!(recipient, [0x55; 300]);
        assert_eq!(
            session_search(tab.0, 1, 1, 0, 0, std::ptr::null(), 1),
            INVALID
        );
        assert_eq!(
            session_search(tab.0, 1, 1, 0, 0, std::ptr::null(), 513),
            INVALID
        );
        assert_eq!(
            session_search(tab.0, 1, 1, 0, 0, value.as_ptr(), value.len()),
            ACCEPTED
        );
        assert!(!session_next(tab.0, &mut record));
    }
}

/// A page with many pictures failed in the app alone, since this boundary
/// kept a smaller ceiling than the renderer it reads from.
#[test]
fn the_longest_list_of_names_crosses_this_boundary() {
    use protocol::{Operation, PageScan, Phase, References};
    let name = |n: usize| format!("{n:0>2048}");
    let names = References {
        names: (0..128).map(name).collect(),
    };
    let id = Operation::new(1, 2, 3).unwrap();
    let mut reply = Vec::new();
    PageScan::write_names(&names, &mut reply, id, Phase::Images).unwrap();
    let limit = crate::wire::max_reply(crate::tab::Awaiting::Names(Phase::Images));
    assert_eq!(reply.len(), limit);
    assert_eq!(
        PageScan::read_names(&reply[..], id, Phase::Images),
        Ok(names)
    );
}
