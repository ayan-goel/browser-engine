use super::*;
use crate::site::{COLOR, GUIDE, HOME};
use Capability::MockViewerHandoff;
use Trigger::UserGesture;

fn selected() -> (Actions, Document) {
    let mut actions = Actions::default();
    let doc = actions.open(Mode::Normal, HOME).unwrap();
    actions.select(Some(&doc)).unwrap();
    (actions, doc)
}

fn prompt(actions: &mut Actions, doc: &Document) -> Prompt {
    actions.prompt(doc, MockViewerHandoff, UserGesture).unwrap()
}

#[test]
fn only_exact_committed_documents_can_participate() {
    let mut actions = Actions::default();
    for address in [
        "https://reader.example/index.html",
        "fixture://other/index.html",
        "fixture://reader/unknown.html",
        "fixture://reader/guide.html?secret",
        "guide.html",
    ] {
        assert!(matches!(
            actions.open(Mode::Normal, address),
            Err(Error::Unsupported)
        ));
    }
    let doc = actions
        .open(Mode::Private, "fixture://reader/guide.html#part")
        .unwrap();
    actions.select(Some(&doc)).unwrap();
    let request = prompt(&mut actions, &doc);
    assert_eq!(request.origin().to_string(), "fixture://reader");
    assert_eq!(request.mode(), Mode::Private);
    assert_eq!(request.capability(), MockViewerHandoff);
}

#[test]
fn unsolicited_background_popup_and_unknown_requests_never_prompt() {
    let (mut actions, doc) = selected();
    let other = actions.open(Mode::Private, GUIDE).unwrap();
    assert!(matches!(
        actions.prompt(&other, MockViewerHandoff, UserGesture),
        Err(Error::Background)
    ));
    assert!(matches!(
        actions.prompt(&doc, MockViewerHandoff, Trigger::Unsolicited),
        Err(Error::Unsolicited)
    ));
    for capability in [Capability::Popup, Capability::Unsupported] {
        assert!(matches!(
            actions.prompt(&doc, capability, UserGesture),
            Err(Error::Unsupported)
        ));
    }
    let request = prompt(&mut actions, &doc);
    assert!(matches!(
        actions.prompt(&doc, MockViewerHandoff, UserGesture),
        Err(Error::Busy)
    ));
    assert_eq!(actions.handoff(&doc, &request), Err(Error::Unapproved));
    actions.decide(&doc, &request, Decision::Deny).unwrap();
    assert_eq!(actions.handoff(&doc, &request), Err(Error::Stale));
}

#[test]
fn only_the_approved_prompt_works_once() {
    let (mut actions, doc) = selected();
    let first = prompt(&mut actions, &doc);
    actions.decide(&doc, &first, Decision::AllowOnce).unwrap();
    assert_eq!(
        actions.decide(&doc, &first, Decision::AllowOnce),
        Err(Error::Stale)
    );
    actions.handoff(&doc, &first).unwrap();
    let second = prompt(&mut actions, &doc);
    assert_eq!(
        actions.decide(&doc, &first, Decision::AllowOnce),
        Err(Error::Stale)
    );
    actions.decide(&doc, &second, Decision::AllowOnce).unwrap();
    assert_eq!(actions.handoff(&doc, &first), Err(Error::Stale));
    actions.handoff(&doc, &second).unwrap();
    assert_eq!(actions.handoff(&doc, &second), Err(Error::Stale));
}

#[test]
fn owner_and_foreground_are_checked_again_at_reply_and_use() {
    let (mut actions, doc) = selected();
    let (mut foreign, twin) = selected();
    let other = actions.open(Mode::Private, HOME).unwrap();
    let request = prompt(&mut actions, &doc);
    let _foreign_request = prompt(&mut foreign, &twin);
    assert_eq!(
        foreign.decide(&twin, &request, Decision::AllowOnce),
        Err(Error::Stale)
    );
    assert_eq!(actions.select(Some(&twin)), Err(Error::Stale));
    assert_eq!(
        actions.decide(&other, &request, Decision::AllowOnce),
        Err(Error::Background)
    );
    actions.decide(&doc, &request, Decision::AllowOnce).unwrap();
    assert_eq!(actions.handoff(&other, &request), Err(Error::Background));
    actions.select(Some(&other)).unwrap();
    assert_eq!(actions.handoff(&other, &request), Err(Error::Stale));
    actions.select(Some(&doc)).unwrap();
    assert_eq!(actions.handoff(&doc, &request), Err(Error::Stale));
    let request = prompt(&mut actions, &doc);
    actions.select(None).unwrap();
    assert_eq!(
        actions.decide(&doc, &request, Decision::AllowOnce),
        Err(Error::Background)
    );
}

#[test]
fn stop_navigation_and_close_retire_pending_and_approved_requests() {
    for approved in [false, true] {
        for event in ["stop", "reload", "replace", "failed", "close"] {
            let (mut actions, doc) = selected();
            let request = prompt(&mut actions, &doc);
            if approved {
                actions.decide(&doc, &request, Decision::AllowOnce).unwrap();
            }
            let current = match event {
                "stop" => {
                    actions.stop(&doc).unwrap();
                    doc
                }
                "failed" => {
                    assert!(actions.navigate(&doc, "file:///test").is_err());
                    doc
                }
                "close" => {
                    actions.close(&doc).unwrap();
                    assert_eq!(actions.select(Some(&doc)), Err(Error::Stale));
                    let next = actions.open(Mode::Normal, HOME).unwrap();
                    actions.select(Some(&next)).unwrap();
                    next
                }
                _ => {
                    let next = actions
                        .navigate(&doc, if event == "reload" { HOME } else { COLOR })
                        .unwrap();
                    assert_eq!(actions.select(Some(&doc)), Err(Error::Stale));
                    next
                }
            };
            assert_eq!(
                actions.decide(&current, &request, Decision::AllowOnce),
                Err(Error::Stale)
            );
            assert_eq!(actions.handoff(&current, &request), Err(Error::Stale));
            prompt(&mut actions, &current);
        }
    }
}

#[test]
fn live_document_limit_releases_on_close_without_disturbing_selection() {
    let (mut actions, doc) = selected();
    let request = prompt(&mut actions, &doc);
    for _ in 1..15 {
        actions.open(Mode::Normal, HOME).unwrap();
    }
    let last = actions.open(Mode::Normal, GUIDE).unwrap();
    assert!(matches!(
        actions.open(Mode::Private, COLOR),
        Err(Error::Limit)
    ));
    let next = actions.navigate(&last, COLOR).unwrap();
    actions.close(&next).unwrap();
    actions.open(Mode::Private, HOME).unwrap();
    actions.decide(&doc, &request, Decision::AllowOnce).unwrap();
    actions.handoff(&doc, &request).unwrap();
}
