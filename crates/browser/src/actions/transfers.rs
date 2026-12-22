use super::*;
use crate::site::HOME;
use Capability::{ChooseUpload, Download};
use Trigger::UserGesture;

mod lifecycle;
mod limits;

fn selected() -> (Actions, Document) {
    let mut actions = Actions::default();
    let doc = actions.open(Mode::Normal, HOME).unwrap();
    actions.select(Some(&doc)).unwrap();
    (actions, doc)
}

fn approved(actions: &mut Actions, doc: &Document, capability: Capability) -> Prompt {
    let prompt = actions.prompt(doc, capability, UserGesture).unwrap();
    actions.decide(doc, &prompt, Decision::AllowOnce).unwrap();
    prompt
}

fn start(actions: &mut Actions, doc: &Document, name: &str, total: usize) -> Prompt {
    let save = approved(actions, doc, Download);
    let progress = actions
        .start_download(doc, &save, Some(name), total)
        .unwrap();
    assert_eq!(progress, Progress { received: 0, total });
    save
}

fn save_sample(actions: &mut Actions, doc: &Document, name: &str, data: &[u8]) {
    let save = start(actions, doc, name, data.len());
    actions.append(doc, &save, data).unwrap();
    actions.finish(doc, &save).unwrap();
}

#[test]
fn chooser_releases_only_the_selected_sample_once() {
    let (mut actions, doc) = selected();
    for (sample, name, bytes) in [
        (Sample::Note, "note.txt", b"One note".as_slice()),
        (Sample::List, "list.txt", b"A\nB\n".as_slice()),
    ] {
        let request = approved(&mut actions, &doc, ChooseUpload);
        assert!(matches!(
            actions.take_upload(&doc, &request),
            Err(Error::Unapproved)
        ));
        actions.choose(&doc, &request, Some(sample)).unwrap();
        assert_eq!(
            actions.choose(&doc, &request, Some(Sample::Note)),
            Err(Error::Unapproved)
        );
        let upload = actions.take_upload(&doc, &request).unwrap();
        assert_eq!(upload.name, name);
        assert_eq!(upload.bytes, bytes);
        assert!(matches!(
            actions.take_upload(&doc, &request),
            Err(Error::Stale)
        ));
    }
}

#[test]
fn grants_cannot_be_redirected_to_another_capability() {
    let (mut actions, doc) = selected();
    let request = approved(&mut actions, &doc, ChooseUpload);
    assert_eq!(
        actions.start_download(&doc, &request, Some("a.txt"), 1),
        Err(Error::Unapproved)
    );
    assert_eq!(actions.handoff(&doc, &request), Err(Error::Unapproved));
    assert_eq!(actions.choose(&doc, &request, None), Err(Error::Cancelled));
    assert_eq!(
        actions.choose(&doc, &request, Some(Sample::List)),
        Err(Error::Stale)
    );
    let save = approved(&mut actions, &doc, Download);
    assert_eq!(
        actions.choose(&doc, &save, Some(Sample::Note)),
        Err(Error::Unapproved)
    );
    assert_eq!(
        actions.start_download(&doc, &save, None, 1),
        Err(Error::Cancelled)
    );
    assert_eq!(
        actions.start_download(&doc, &save, Some("a.txt"), 1),
        Err(Error::Stale)
    );
}

#[test]
fn only_exact_completion_can_be_revealed_and_duplicate_refusal_preserves_it() {
    let (mut actions, doc) = selected();
    let name = "Demo-1_test.txt";
    let save = start(&mut actions, &doc, name, 6);
    for (data, received) in [(b"ab".as_slice(), 2), (b"cdef".as_slice(), 6)] {
        let progress = actions.append(&doc, &save, data).unwrap();
        assert_eq!(progress, Progress { received, total: 6 });
        assert!(matches!(
            actions.reveal(&doc, name, UserGesture),
            Err(Error::Missing)
        ));
    }
    actions.finish(&doc, &save).unwrap();
    assert_eq!(actions.finish(&doc, &save), Err(Error::Stale));
    assert!(matches!(
        actions.reveal(&doc, name, Trigger::Unsolicited),
        Err(Error::Unsolicited)
    ));
    for duplicate in [name, "demo-1_TEST.TXT"] {
        let retry = approved(&mut actions, &doc, Download);
        assert_eq!(
            actions.start_download(&doc, &retry, Some(duplicate), 2),
            Err(Error::Collision)
        );
        assert_eq!(
            actions.start_download(&doc, &retry, Some("new.txt"), 2),
            Err(Error::Stale)
        );
    }
    let result: &Quarantined = actions.reveal(&doc, name, UserGesture).unwrap();
    assert_eq!(result.name(), name);
    assert_eq!(result.size(), 6);
}

#[test]
fn transfer_callbacks_cannot_bypass_approval_or_replace_a_live_stage() {
    let (mut actions, doc) = selected();
    for capability in [Download, ChooseUpload] {
        assert!(matches!(
            actions.prompt(&doc, capability, Trigger::Unsolicited),
            Err(Error::Unsolicited)
        ));
        let request = actions.prompt(&doc, capability, UserGesture).unwrap();
        assert_eq!(
            actions.choose(&doc, &request, Some(Sample::Note)),
            Err(Error::Unapproved)
        );
        assert_eq!(
            actions.start_download(&doc, &request, Some("a.txt"), 1),
            Err(Error::Unapproved)
        );
        actions.decide(&doc, &request, Decision::Deny).unwrap();
        assert_eq!(actions.append(&doc, &request, b"x"), Err(Error::Stale));
        assert!(matches!(
            actions.take_upload(&doc, &request),
            Err(Error::Stale)
        ));
    }
    let save = start(&mut actions, &doc, "a.txt", 1);
    assert!(matches!(
        actions.prompt(&doc, Download, UserGesture),
        Err(Error::Busy)
    ));
    assert_eq!(
        actions.start_download(&doc, &save, Some("b.txt"), 1),
        Err(Error::Unapproved)
    );
    actions.append(&doc, &save, b"x").unwrap();
    actions.finish(&doc, &save).unwrap();
    actions.reveal(&doc, "a.txt", UserGesture).unwrap();
    assert!(matches!(
        actions.reveal(&doc, "b.txt", UserGesture),
        Err(Error::Missing)
    ));
}
