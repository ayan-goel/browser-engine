use super::*;
use crate::site::{COLOR, GUIDE, HOME};
use Change::*;

fn edit(profile: &mut Snapshot, change: Change<'_>) -> Result<(), Error> {
    *profile = profile.next(Mode::Normal, profile.revision(), change)?;
    Ok(())
}

#[test]
fn visits_and_sessions_require_separate_opt_ins() {
    let mut p = Snapshot::default();
    assert_eq!(edit(&mut p, Visit(HOME)), Err(Error::Disabled));
    edit(&mut p, RecordHistory(true)).unwrap();
    assert_eq!(edit(&mut p, SaveTabs(&[GUIDE])), Err(Error::Disabled));
    for key in [HOME, GUIDE, COLOR, HOME] {
        edit(&mut p, Visit(key)).unwrap();
    }
    assert_eq!(p.history(), [HOME, COLOR, GUIDE]);
    assert_eq!(p.find_history("GuIdE").unwrap(), [GUIDE]);
    assert!(p.find_history(&"x".repeat(128)).unwrap().is_empty());
    assert_eq!(p.find_history(&"x".repeat(129)), Err(Error::Limit));
    edit(&mut p, RecordHistory(false)).unwrap();
    assert_eq!(edit(&mut p, Visit(COLOR)), Err(Error::Disabled));
    assert_eq!(p.history(), [HOME, COLOR, GUIDE]);
}

#[test]
fn reject_private_commands_and_unsafe_keys_without_partial_capture() {
    let mut p = Snapshot::default();
    edit(&mut p, RecordHistory(true)).unwrap();
    edit(&mut p, Restore(true)).unwrap();
    edit(&mut p, SaveTabs(&[GUIDE])).unwrap();
    for command in [
        Visit(HOME),
        ConfirmBookmark(HOME),
        SaveTabs(&[COLOR]),
        ClearHistory,
        Restore(false),
        ClearPreferences,
        Remove(HOME),
        RemoveVisit(HOME),
        Rename(HOME, "Title"),
    ] {
        assert_eq!(
            p.next(Mode::Private, p.revision(), command),
            Err(Error::Private)
        );
    }
    for target in [
        "fixture://reader/index.html#sensitive",
        "fixture://reader/guide.html?",
        "fixture://reader/guide.html?key=secret",
        "fixture://guest@reader/index.html",
        "fixture://reader/color.css",
        "fixture://reader/./guide.html",
        "https://reader/index.html",
        "fixture://reader/color.html\0hidden",
        "index.html",
    ] {
        for command in [
            Visit(target),
            RemoveVisit(target),
            ConfirmBookmark(target),
            SaveTabs(&[HOME, target]),
        ] {
            assert_eq!(edit(&mut p, command), Err(Error::Invalid));
        }
    }
    assert_eq!(p.tabs(), [GUIDE]);
    assert!(p.history().is_empty());
    assert!(p.bookmarks().is_empty());
}

#[test]
fn confirmed_bookmarks_offer_explicit_safe_names_and_local_search() {
    let mut p = Snapshot::default();
    assert_eq!(edit(&mut p, Rename(HOME, "Hello")), Err(Error::Missing));
    edit(&mut p, ConfirmBookmark(HOME)).unwrap();
    edit(&mut p, ConfirmBookmark(GUIDE)).unwrap();
    for name in [
        "",
        " ",
        " lead",
        "tab\t",
        "a\nb",
        "https://secret",
        "a@b",
        "a\u{202e}b",
    ] {
        assert_eq!(edit(&mut p, Rename(HOME, name)), Err(Error::Invalid));
    }
    for len in [63, 64] {
        edit(&mut p, Rename(HOME, &"x".repeat(len))).unwrap();
    }
    assert_eq!(
        edit(&mut p, Rename(HOME, &"x".repeat(65))),
        Err(Error::Limit)
    );
    edit(&mut p, Rename(HOME, "Café 2")).unwrap();
    edit(&mut p, ConfirmBookmark(HOME)).unwrap();
    assert_eq!(p.bookmarks().len(), 2);
    assert_eq!(p.find_bookmarks("CAFÉ").unwrap()[0].key(), HOME);
    assert_eq!(p.find_bookmarks("guide").unwrap()[0].key(), GUIDE);
    edit(&mut p, Remove(HOME)).unwrap();
    assert!(p.find_bookmarks("café").unwrap().is_empty());
    assert_eq!(edit(&mut p, Remove(HOME)), Err(Error::Missing));
}

#[test]
fn clear_retires_pending_work_and_restore_is_lazy_and_bounded() {
    let mut p = Snapshot::default();
    edit(&mut p, RecordHistory(true)).unwrap();
    edit(&mut p, Restore(true)).unwrap();
    edit(&mut p, ConfirmBookmark(GUIDE)).unwrap();
    for size in [15, 16] {
        edit(&mut p, SaveTabs(&vec![COLOR; size])).unwrap();
    }
    assert_eq!(edit(&mut p, SaveTabs(&[COLOR; 17])), Err(Error::Limit));
    edit(&mut p, SaveTabs(&[GUIDE, COLOR, GUIDE])).unwrap();
    assert_eq!(p.tabs(), [GUIDE, COLOR, GUIDE]);
    assert!(p.history().is_empty());
    let ticket = p.revision();
    edit(&mut p, ClearHistory).unwrap();
    assert!(p.tabs().is_empty());
    assert_eq!(
        p.next(Mode::Normal, ticket, Visit(GUIDE)),
        Err(Error::Stale)
    );
    edit(&mut p, Visit(COLOR)).unwrap();
    edit(&mut p, SaveTabs(&[GUIDE])).unwrap();
    edit(&mut p, ClearPreferences).unwrap();
    assert!(p.tabs().is_empty());
    assert!(!p.restoring() && !p.recording());
    assert_eq!(p.history(), [COLOR]);
    edit(&mut p, ClearHistory).unwrap();
    assert!(p.history().is_empty());
    assert_eq!(p.bookmarks()[0].key(), GUIDE);
}
