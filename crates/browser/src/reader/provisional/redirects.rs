use super::*;

#[test]
fn redirect_retires_old_hop_and_commits_only_the_final_location() {
    let mut reader = open();
    let first = start(&mut reader, "open:color.html");
    let id = first.ticket();
    let old = first.prepare(&measure).unwrap();
    let guide = reader.dispatch(id, Some("guide.html")).unwrap();
    assert_ne!(guide.ticket(), id);
    assert_eq!(reader.pending(), Some((guide.ticket(), GUIDE)));
    assert_eq!(reader.snapshot().url, HOME);
    assert_eq!(reader.snapshot().title, "Reading the web");
    assert!(!reader.commit(old, &measure));
    assert!(!reader.cancel(id));
    assert!(!reader.fail(id, BrokerError::Transport));
    assert!(reader.dispatch(id, Some("file:///a")).is_none());
    assert!(reader.snapshot().error.is_none());
    let last = reader.dispatch(guide.ticket(), Some("#section")).unwrap();
    assert!(guide.prepare(&measure).is_none());
    assert_eq!(
        reader.pending(),
        Some((last.ticket(), "fixture://reader/guide.html#section"))
    );
    assert!(reader.commit(last.prepare(&measure).unwrap(), &measure));
    assert_eq!(reader.snapshot().url, "fixture://reader/guide.html#section");
    assert_eq!(reader.snapshot().title, "Where the line breaks");
    assert_eq!(reader.requests, 3);
    assert_eq!(reader.navigation_counts(), (2, 1));
    reader.event("back", 0., 0., &measure);
    assert_eq!(reader.snapshot().url, HOME);
    assert!(!reader.snapshot().can_back);
}

#[test]
fn redirected_duplicate_keeps_forward_but_a_new_read_branches() {
    let mut reader = open();
    reader.event("open:color.html", 0., 0., &measure);
    reader.event("back", 0., 0., &measure);
    let first = start(&mut reader, "open:guide.html");
    let home = reader.dispatch(first.ticket(), Some("index.html")).unwrap();
    assert!(reader.commit(home.prepare(&measure).unwrap(), &measure));
    assert!(!reader.snapshot().can_back && reader.snapshot().can_forward);
    let next = start(&mut reader, "open:color.html");
    let branch = reader.dispatch(next.ticket(), Some("guide.html")).unwrap();
    assert!(reader.snapshot().can_forward);
    assert!(reader.commit(branch.prepare(&measure).unwrap(), &measure));
    assert!(reader.snapshot().can_back && !reader.snapshot().can_forward);
    let reload = start(&mut reader, "reload");
    let redirected = reader
        .dispatch(reload.ticket(), Some("color.html"))
        .unwrap();
    assert!(reader.commit(redirected.prepare(&measure).unwrap(), &measure));
    assert_eq!(reader.snapshot().url, COLOR);
    reader.event("back", 0., 0., &measure);
    assert_eq!(reader.snapshot().url, HOME);
    assert!(!reader.snapshot().can_back);
}

#[test]
fn redirect_count_and_destination_policy_fail_closed() {
    let mut reader = open();
    for target in [
        "",
        "file:///a",
        "https://example.com",
        "color.css",
        "guide.\nhtml",
        &format!("guide.html#{}", "x".repeat(4096)),
    ] {
        let old = start(&mut reader, "open:guide.html");
        assert!(reader.dispatch(old.ticket(), Some(target)).is_none());
        assert!(old.prepare(&measure).is_none());
        assert_eq!(reader.pending(), None);
        assert!(reader.snapshot().error.is_some());
        assert_eq!(reader.snapshot().url, HOME);
    }
    for hops in 4..=6 {
        let mut job = start(&mut reader, "open:guide.html");
        for _ in 0..hops.min(5) {
            job = reader.dispatch(job.ticket(), Some("guide.html")).unwrap();
        }
        if hops == 6 {
            assert!(reader.dispatch(job.ticket(), Some("guide.html")).is_none());
            assert!(job.prepare(&measure).is_none());
            assert_eq!(reader.pending(), None);
            assert!(reader.snapshot().error.unwrap().contains("redirect"));
        } else {
            assert!(reader.commit(job.prepare(&measure).unwrap(), &measure));
            assert_eq!(reader.snapshot().url, GUIDE);
            reader.event("back", 0., 0., &measure);
        }
        assert_eq!(reader.snapshot().url, HOME);
        assert!(!reader.snapshot().can_back);
    }
    assert_eq!(reader.navigation_counts(), (4, 4));
}

#[test]
fn a_fragment_has_no_request_to_redirect() {
    let mut reader = open();
    let job = start(&mut reader, "open:#navigation");
    assert!(reader.dispatch(job.ticket(), Some("guide.html")).is_none());
    assert!(reader.commit(job.prepare(&measure).unwrap(), &measure));
    assert!(reader.snapshot().url.ends_with("#navigation"));
    assert_eq!(reader.navigation_counts(), (0, 1));
}

#[test]
fn redirect_address_budget_counts_raw_bytes_before_trimming() {
    let mut reader = open();
    for bytes in 4095..=4097 {
        let job = start(&mut reader, "open:color.html");
        let padded = format!("{:bytes$}", "guide.html");
        let next = reader.dispatch(job.ticket(), Some(&padded));
        if bytes <= 4096 {
            assert_eq!(reader.pending(), Some((next.unwrap().ticket(), GUIDE)));
        } else {
            assert!(next.is_none());
            assert!(reader.pending().is_none());
            assert!(reader.snapshot().error.is_some());
        }
    }
}

#[test]
fn traversal_redirect_to_current_url_cannot_duplicate_it_on_the_opposite_stack() {
    for command in ["back", "forward"] {
        let mut reader = open();
        reader.event("open:guide.html", 0., 0., &measure);
        if command == "forward" {
            reader.event("back", 0., 0., &measure);
        }
        let current = reader.snapshot().url.to_owned();
        let job = start(&mut reader, command);
        let final_job = reader.dispatch(job.ticket(), Some(&current)).unwrap();
        assert!(reader.commit(final_job.prepare(&measure).unwrap(), &measure));
        assert_eq!(reader.snapshot().url, current);
        assert!(!reader.snapshot().can_back && !reader.snapshot().can_forward);
    }
}
