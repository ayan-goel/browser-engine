use super::*;

#[test]
fn refuse_paths_hidden_files_ambiguous_and_oversize_names() {
    let (mut actions, doc) = selected();
    for name in [
        "",
        ".",
        "..",
        ".txt",
        ".hidden.txt",
        "a..txt",
        "a/b.txt",
        "/a.txt",
        "a\\b.txt",
        "file:a.txt",
        "a%2Fb.txt",
        "a\0.txt",
        "a\n.txt",
        "a\u{202e}.txt",
        "a.txt ",
        "a.txt.app",
        "a.exe.txt",
        "-a.txt",
        &format!("{}.txt", "x".repeat(61)),
    ] {
        let save = approved(&mut actions, &doc, Download);
        assert_eq!(
            actions.start_download(&doc, &save, Some(name), 1),
            Err(Error::UnsafeName)
        );
        assert!(actions.pending.is_none());
    }
    for length in [1, 59, 60] {
        let name = format!("{}.txt", "x".repeat(length));
        save_sample(&mut actions, &doc, &name, b"x");
        actions.reveal(&doc, &name, UserGesture).unwrap();
    }
}

#[test]
fn byte_limit_and_length_errors_are_terminal() {
    let (mut actions, doc) = selected();
    let limit = 64 * 1024;
    for size in [0, limit - 1, limit] {
        save_sample(&mut actions, &doc, &format!("n{size}.txt"), &vec![1; size]);
    }
    for size in [limit + 1, usize::MAX] {
        let request = approved(&mut actions, &doc, Download);
        assert_eq!(
            actions.start_download(&doc, &request, Some("a.txt"), size),
            Err(Error::Limit)
        );
        assert!(actions.pending.is_none());
    }
    let save = start(&mut actions, &doc, "a.txt", 2);
    actions.append(&doc, &save, b"a").unwrap();
    assert_eq!(actions.append(&doc, &save, b"bc"), Err(Error::SizeMismatch));
    assert_eq!(actions.finish(&doc, &save), Err(Error::Stale));
    let retry = start(&mut actions, &doc, "a.txt", 2);
    actions.append(&doc, &retry, b"a").unwrap();
    assert_eq!(actions.finish(&doc, &retry), Err(Error::SizeMismatch));
    assert_eq!(actions.append(&doc, &retry, b"b"), Err(Error::Stale));
    save_sample(&mut actions, &doc, "a.txt", b"ab");
}

#[test]
fn completed_entry_limit_refuses_without_evicting_and_clear_releases_space() {
    let (mut actions, doc) = selected();
    for index in 0..8 {
        save_sample(&mut actions, &doc, &format!("item{index}.txt"), b"x");
    }
    let request = approved(&mut actions, &doc, Download);
    assert_eq!(
        actions.start_download(&doc, &request, Some("ninth.txt"), 1),
        Err(Error::Limit)
    );
    for index in 0..8 {
        actions
            .reveal(&doc, &format!("item{index}.txt"), UserGesture)
            .unwrap();
    }
    actions.clear_transfers(&doc, UserGesture).unwrap();
    save_sample(&mut actions, &doc, "ninth.txt", b"x");
}
