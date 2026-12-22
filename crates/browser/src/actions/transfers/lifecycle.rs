use super::*;

#[test]
fn cancellation_releases_name_and_stale_events_cannot_affect_retry() {
    let (mut actions, doc) = selected();
    let first = start(&mut actions, &doc, "a.txt", 2);
    actions.append(&doc, &first, b"x").unwrap();
    actions.cancel(&doc, &first).unwrap();
    assert!(actions.pending.is_none());
    assert!(matches!(
        actions.reveal(&doc, "a.txt", UserGesture),
        Err(Error::Missing)
    ));
    let next = start(&mut actions, &doc, "a.txt", 2);
    assert_eq!(actions.append(&doc, &first, b"x"), Err(Error::Stale));
    assert_eq!(actions.cancel(&doc, &first), Err(Error::Stale));
    assert_eq!(actions.finish(&doc, &first), Err(Error::Stale));
    actions.append(&doc, &next, b"ab").unwrap();
    actions.finish(&doc, &next).unwrap();
}

#[test]
fn stop_navigation_and_close_drop_stages_and_chooser_selections() {
    for action in [Download, ChooseUpload] {
        for event in ["stop", "replace", "close", "blur", "clear"] {
            let (mut actions, doc) = selected();
            let prompt = approved(&mut actions, &doc, action);
            if action == Download {
                actions
                    .start_download(&doc, &prompt, Some("a.txt"), 3)
                    .unwrap();
                actions.append(&doc, &prompt, b"ab").unwrap();
            } else {
                actions.choose(&doc, &prompt, Some(Sample::Note)).unwrap();
            }
            let current = match event {
                "stop" => {
                    actions.stop(&doc).unwrap();
                    doc
                }
                "clear" => {
                    actions.clear_transfers(&doc, UserGesture).unwrap();
                    doc
                }
                "close" => {
                    actions.close(&doc).unwrap();
                    let next = actions.open(Mode::Normal, HOME).unwrap();
                    actions.select(Some(&next)).unwrap();
                    next
                }
                "blur" => {
                    actions.select(None).unwrap();
                    actions.select(Some(&doc)).unwrap();
                    doc
                }
                _ => actions.navigate(&doc, HOME).unwrap(),
            };
            assert!(actions.pending.is_none());
            assert_eq!(actions.finish(&current, &prompt), Err(Error::Stale));
            assert!(matches!(
                actions.take_upload(&current, &prompt),
                Err(Error::Stale)
            ));
            save_sample(&mut actions, &current, "a.txt", b"retry");
        }
    }
}

#[test]
fn only_live_same_mode_tabs_share_completed_names() {
    let (mut actions, normal) = selected();
    let private = actions.open(Mode::Private, HOME).unwrap();
    let other = actions.open(Mode::Private, HOME).unwrap();
    save_sample(&mut actions, &normal, "a.txt", b"normal");
    actions.select(Some(&private)).unwrap();
    assert!(matches!(
        actions.reveal(&normal, "a.txt", UserGesture),
        Err(Error::Background)
    ));
    assert!(matches!(
        actions.reveal(&private, "a.txt", UserGesture),
        Err(Error::Missing)
    ));
    save_sample(&mut actions, &private, "a.txt", b"private");
    actions.close(&private).unwrap();
    actions.select(Some(&other)).unwrap();
    assert_eq!(
        actions.reveal(&other, "a.txt", UserGesture).unwrap().size(),
        7
    );
    actions.close(&other).unwrap();
    let reopened = actions.open(Mode::Private, HOME).unwrap();
    actions.select(Some(&reopened)).unwrap();
    assert!(matches!(
        actions.reveal(&reopened, "a.txt", UserGesture),
        Err(Error::Missing)
    ));
    actions.select(Some(&normal)).unwrap();
    assert_eq!(
        actions
            .reveal(&normal, "a.txt", UserGesture)
            .unwrap()
            .size(),
        6
    );
}

#[test]
fn clearing_transfers_preserves_other_mode_and_unrelated_decisions() {
    let (mut actions, doc) = selected();
    let private = actions.open(Mode::Private, HOME).unwrap();
    save_sample(&mut actions, &doc, "a.txt", b"normal");
    actions.select(Some(&private)).unwrap();
    save_sample(&mut actions, &private, "b.txt", b"private");
    assert_eq!(
        actions.clear_transfers(&doc, UserGesture),
        Err(Error::Background)
    );
    let handoff = approved(&mut actions, &private, Capability::MockViewerHandoff);
    assert_eq!(
        actions.clear_transfers(&private, Trigger::Unsolicited),
        Err(Error::Unsolicited)
    );
    actions.reveal(&private, "b.txt", UserGesture).unwrap();
    actions.clear_transfers(&private, UserGesture).unwrap();
    actions.handoff(&private, &handoff).unwrap();
    assert!(matches!(
        actions.reveal(&private, "b.txt", UserGesture),
        Err(Error::Missing)
    ));
    actions.select(Some(&doc)).unwrap();
    actions.reveal(&doc, "a.txt", UserGesture).unwrap();
}
