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
