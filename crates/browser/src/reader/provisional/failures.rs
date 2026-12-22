use super::*;

#[test]
fn idle_failure_is_scoped_to_the_original_document_until_manual_recovery() {
    let mut reader = open();
    let mut sibling = open();
    let idle = reader.document();
    reader.begin(idle, "renderer-failed", 0., 0., &measure);
    assert!(reader.snapshot().error.unwrap().contains("Reload"));
    sibling.event("open:guide.html", 0., 0., &measure);
    assert_eq!(sibling.snapshot().url, GUIDE);
    assert_eq!(reader.document(), idle);
    assert_eq!(reader.navigation_counts(), (0, 0));
    reader.event("reload", 0., 0., &measure);
    assert_ne!(reader.document(), idle);
    reader.begin(idle, "renderer-failed", 0., 0., &measure);
    assert!(reader.snapshot().error.is_none());
    assert!(!reader.snapshot().can_back);
    assert_eq!(reader.navigation_counts(), (1, 1));
}

#[test]
fn failure_preserves_both_history_stacks_and_requires_explicit_recovery() {
    let mut reader = open();
    for action in ["open:guide.html", "open:color.html", "back", "next"] {
        reader.event(action, 0., 0., &measure);
    }
    let doc = reader.document();
    let focus = reader.snapshot().focus;
    let scroll = reader.snapshot().scroll;
    for (failure, message) in [
        (BrokerError::Response(StaticError::Status(404)), "404"),
        (BrokerError::Transport, "connection"),
    ] {
        let job = start(&mut reader, "back");
        let id = job.ticket();
        reader.begin(doc, "renderer-failed", 0., 0., &measure);
        assert_eq!(reader.pending(), Some((id, HOME)));
        assert!(reader.snapshot().error.is_none());
        let ready = job.prepare(&measure).unwrap();
        assert!(reader.fail(id, failure));
        assert!(!reader.commit(ready, &measure));
        assert!(reader.snapshot().error.unwrap().contains(message));
        assert_eq!(reader.pending(), None);
        assert_eq!(reader.document(), doc);
        assert_eq!(reader.snapshot().url, GUIDE);
        assert_eq!(reader.snapshot().scroll, scroll);
        assert_eq!(reader.snapshot().focus, focus);
        assert!(reader.snapshot().can_back && reader.snapshot().can_forward);
    }
    reader.event("reload", 0., 0., &measure);
    assert_ne!(reader.document(), doc);
    assert_eq!(reader.snapshot().scroll, scroll);
    assert!(reader.snapshot().error.is_none() && reader.snapshot().can_forward);
    reader.event("back", 0., 0., &measure);
    assert_eq!(reader.snapshot().url, HOME);
    assert!(!reader.snapshot().can_back);
}

#[test]
fn retry_is_one_shot_and_preserves_a_failed_traversal() {
    let mut reader = open();
    reader.event("open:guide.html", 0., 0., &measure);
    reader.event("open:color.html", 0., 0., &measure);
    let failed = start(&mut reader, "back");
    assert!(reader.fail(failed.ticket(), BrokerError::Transport));
    let frame = reader.snapshot();
    assert_eq!(frame.url, COLOR);
    assert_eq!(frame.failed_address, Some(GUIDE));
    let token = frame.retry;
    assert_ne!(token, 0);
    reader.event("resize", 400., 300., &measure);
    assert_eq!(reader.snapshot().retry, token);
    let again = start(&mut reader, &format!("retry:{token}"));
    assert_ne!(again.ticket(), failed.ticket());
    reader.event(&format!("retry:{token}"), 0., 0., &measure);
    assert_eq!(reader.pending().unwrap().0, again.ticket());
    assert!(reader.commit(again.prepare(&measure).unwrap(), &measure));
    assert_eq!(reader.snapshot().url, GUIDE);
    assert!(reader.snapshot().can_forward);
    assert_eq!(reader.snapshot().failed_address, None);
    reader.event("forward", 0., 0., &measure);
    assert_eq!(reader.snapshot().url, COLOR);
    assert_eq!(reader.fixture_counts(), (5, 4));
}

#[test]
fn retry_never_replays_a_denial_certificate_or_private_fragment() {
    use super::navigation::LoadFailure;
    let mut reader = open();
    for (command, reason) in [
        ("open:guide.html", LoadFailure::Certificate),
        ("open:guide.html", BrokerError::Denied.into()),
        ("open:guide.html#private", BrokerError::Transport.into()),
    ] {
        let job = start(&mut reader, command);
        assert!(reader.fail(job.ticket(), reason));
        assert_eq!(reader.snapshot().failed_address, Some(GUIDE));
        assert_eq!(reader.snapshot().retry, 0);
        reader.event("retry:0", 0., 0., &measure);
        assert_eq!(reader.snapshot().url, HOME);
    }
    let bad = start(&mut reader, "open:guide.html");
    assert!(reader.fail(bad.ticket(), BrokerError::NotReady));
    let old = reader.snapshot().retry;
    reader.event("open:https://user@invalid.test/", 0., 0., &measure);
    assert_eq!(reader.snapshot().failed_address, None);
    reader.event(&format!("retry:{old}"), 0., 0., &measure);
    assert_eq!(reader.fixture_counts(), (4, 0));
}
