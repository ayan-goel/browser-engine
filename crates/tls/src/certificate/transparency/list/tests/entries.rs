//! One log entry at a time: identity, state, history and dates.
use super::*;
use crate::certificate::transparency::tests::State;
use ring::digest::{SHA256, digest};

fn entry(state: &str, extra: &str) -> Result<List, Refusal> {
    let key = config(VECTOR.keys).swap_remove(0);
    read(&document(&[operator("One", &[log(&key, state, extra)])]))
}

fn usable_with(extra: &str) -> Result<List, Refusal> {
    entry(&format!(r#"{{"usable":{SINCE}}}"#), extra)
}

#[test]
fn each_documented_state_maps_to_one_rule() {
    let parsed = |state: &str| entry(state, "").map(|list| list.logs[0].1.state);
    for (name, state) in [
        ("pending", State::Pending),
        ("qualified", State::Qualified),
        ("usable", State::Usable),
        ("readonly", State::Readonly),
        ("rejected", State::Rejected),
        // 2025-06-01 in milliseconds.
        (
            "retired",
            State::Retired {
                at_ms: 1_748_736_000_000,
            },
        ),
    ] {
        assert_eq!(parsed(&format!(r#"{{"{name}":{SINCE}}}"#)), Ok(state));
    }
    for (bad, refusal) in [
        ("{}".to_owned(), Refusal::State),
        (
            format!(r#"{{"usable":{SINCE},"retired":{SINCE}}}"#),
            Refusal::State,
        ),
        (format!(r#"{{"Usable":{SINCE}}}"#), Refusal::State),
        (format!(r#"{{"trusted":{SINCE}}}"#), Refusal::State),
        (r#""usable""#.to_owned(), Refusal::Type),
        (r#"{"usable":{}}"#.to_owned(), Refusal::Missing),
        // Only a read-only log has a final tree head.
        (
            r#"{"usable":{"timestamp":"2025-06-01T00:00:00Z","final_tree_head":{}}}"#.to_owned(),
            Refusal::Undocumented,
        ),
    ] {
        assert_eq!(parsed(&bad), Err(refusal), "{bad}");
    }
}

#[test]
fn a_state_may_begin_at_our_fetch_but_not_after_it() {
    // CHECKED is 2027-01-02 00:00:00 UTC.
    let at = |time: &str| entry(&format!(r#"{{"retired":{{"timestamp":"{time}"}}}}"#), "").err();
    assert_eq!(at("2027-01-02T00:00:00Z"), None);
    assert_eq!(at("2027-01-02T00:00:01Z"), Some(Refusal::Future));
}

#[test]
fn only_one_date_spelling_is_accepted() {
    let at = |time: &str| entry(&format!(r#"{{"usable":{{"timestamp":"{time}"}}}}"#), "").err();
    assert_eq!(at("2024-02-29T23:59:59Z"), None);
    for bad in [
        "2025-02-29T00:00:00Z",
        "2025-13-01T00:00:00Z",
        "2025-01-01T24:00:00Z",
        "2025-01-01T00:00:60Z",
        "2025-01-01T00:00:00.000Z",
        "2025-01-01T00:00:00+00:00",
        "2025-01-01 00:00:00Z",
        "2025-01-01t00:00:00z",
        "2025-1-1T00:00:00Z",
        "+025-01-01T00:00:00Z",
        "1969-12-31T23:59:59Z",
        "",
    ] {
        assert_eq!(at(bad), Some(Refusal::Time), "{bad}");
    }
}

#[test]
fn a_listed_id_must_be_the_hash_of_the_listed_key() {
    let keys = config(VECTOR.keys);
    let good = usable(&keys[0]);
    let id = |spki: &[u8]| build::base64(digest(&SHA256, spki).as_ref());
    let (first, second) = (id(&keys[0]), id(&keys[1]));
    let with = |entry: String| read(&document(&[operator("One", &[entry])])).err();
    assert_eq!(with(good.clone()), None);
    for bad in [
        second,
        first[..40].to_owned(),
        first.trim_end_matches('=').to_owned(),
        first.replace('=', "=="),
        String::new(),
    ] {
        let changed = good.replace(&first, &bad);
        assert_eq!(with(changed), Some(Refusal::Identity), "{bad}");
    }
}

#[test]
fn base64_has_one_spelling() {
    let decode = super::super::base64::decode;
    for (text, bytes) in [
        ("", &b""[..]),
        ("Zg==", b"f"),
        ("Zm8=", b"fo"),
        ("Zm9v", b"foo"),
        ("+/+/", &[0xfb, 0xff, 0xbf]),
    ] {
        assert_eq!(decode(text).as_deref(), Some(bytes));
    }
    for bad in [
        "Zg", "Zg=", "Zh==", "Zm9=", "Zg==Zg==", "=Zg=", "Z===", "====", "Zm 9", "-_-_", "Zm9v\n",
    ] {
        assert_eq!(decode(bad), None, "{bad}");
    }
}

#[test]
fn any_transfer_leaves_the_operator_unknown() {
    let history = |entries: &str| usable_with(&format!(r#","previous_operators":[{entries}]"#));
    assert_eq!(history("").unwrap().logs[0].0, Some(0));
    let moved = r#"{"name":"Old","end_time":"2025-01-01T00:00:00Z"}"#;
    assert_eq!(history(moved).unwrap().logs[0].0, None);
    for (bad, refusal) in [
        (r#"{"name":"Old"}"#, Refusal::Missing),
        (r#"{"end_time":"2025-01-01T00:00:00Z"}"#, Refusal::Missing),
        (
            r#"{"name":"","end_time":"2025-01-01T00:00:00Z"}"#,
            Refusal::Operator,
        ),
        (
            r#"{"name":"Old","end_time":"2028-01-01T00:00:00Z"}"#,
            Refusal::Future,
        ),
        (r#""Old""#, Refusal::Type),
    ] {
        assert_eq!(history(bad).err(), Some(refusal), "{bad}");
    }
    // The verifier then gives that log no credit at all.
    let keys = config(VECTOR.keys);
    let state = format!(r#"{{"usable":{SINCE}}}"#);
    let extra = format!(r#","previous_operators":[{moved}]"#);
    let text = document(&[
        operator("One", &[log(&keys[0], &state, &extra)]),
        operator("Two", &[usable(&keys[1])]),
    ]);
    assert_eq!(judge(&text), Err(Failure::TooFewLogs));
}

#[test]
fn an_interval_needs_two_ordered_dates() {
    let interval = |start: &str, end: &str| {
        usable_with(&format!(
            r#","temporal_interval":{{"start_inclusive":"{start}","end_exclusive":"{end}"}}"#
        ))
        .map(|list| list.logs[0].1.expiry)
    };
    let (early, late) = ("2027-01-01T00:00:00Z", "2028-01-01T00:00:00Z");
    assert_eq!(
        interval(early, late),
        Ok(Some((1_798_761_600, 1_830_297_600)))
    );
    assert_eq!(usable_with("").unwrap().logs[0].1.expiry, None);
    for (start, end) in [(early, early), (late, early)] {
        assert_eq!(interval(start, end), Err(Refusal::Interval));
    }
    let open = format!(r#","temporal_interval":{{"start_inclusive":"{early}"}}"#);
    assert_eq!(usable_with(&open).err(), Some(Refusal::Missing));
}

#[test]
fn a_test_or_monitoring_log_earns_nothing_and_an_unknown_kind_is_refused() {
    let kind = |name: &str| {
        usable_with(&format!(r#","log_type":"{name}""#)).map(|list| list.logs[0].1.state)
    };
    assert_eq!(kind("prod"), Ok(State::Usable));
    assert_eq!(kind("test"), Ok(State::Rejected));
    assert_eq!(kind("monitoring_only"), Ok(State::Rejected));
    assert_eq!(kind("Prod"), Err(Refusal::Kind));
}

/// The same log as a tiled one, with its two addresses.
fn tiled(entry: &str) -> String {
    let changed = entry.replace(
        r#""url":"https:\/\/log.invalid\/""#,
        r#""submission_url":"https:\/\/a.invalid","monitoring_url":"https:\/\/b.invalid""#,
    );
    assert_ne!(changed, entry);
    changed
}

fn with_tiled(name: &str, plain: &[String], tiled: &[String]) -> String {
    let member = format!(r#""tiled_logs":[{}],"logs""#, tiled.join(","));
    operator(name, plain).replace(r#""logs""#, &member)
}

#[test]
fn a_tiled_log_counts_like_any_other_under_the_same_rules() {
    let keys = config(VECTOR.keys);
    let (first, second) = (usable(&keys[0]), usable(&keys[1]));
    let two = |one: String, other: String| judge(&document(&[one, other]));
    let one = operator("One", std::slice::from_ref(&first));
    let other = with_tiled("Two", &[], &[tiled(&second)]);
    assert_eq!(two(one.clone(), other), Ok(()));
    // Both kinds of one organization are still one operator.
    let single = with_tiled("One", std::slice::from_ref(&first), &[tiled(&second)]);
    assert_eq!(judge(&document(&[single])), Err(Failure::OneOperator));
    // Neither kind may use the other's addresses or repeat a key.
    let bad = |operator: String| snapshot(&document(&[operator])).err();
    let plain = std::slice::from_ref(&first);
    assert_eq!(bad(with_tiled("One", &[], plain)), Some(Refusal::Missing));
    assert_eq!(
        bad(operator("One", &[tiled(&first)])),
        Some(Refusal::Missing)
    );
    assert_eq!(
        bad(with_tiled("One", plain, &[tiled(&first)])),
        Some(Refusal::Logs)
    );
    let mixed = tiled(&first).replace(r#""mmd""#, r#""url":"x","mmd""#);
    assert_eq!(
        bad(with_tiled("One", &[], &[mixed])),
        Some(Refusal::Undocumented)
    );
}

#[test]
fn the_newer_counter_is_checked_and_decides_nothing() {
    let with = |value: &str| {
        let member = format!(r#""assetVersionV2":{value},"operators""#);
        read(&good().replacen(r#""operators""#, &member, 1)).map(|list| list.revision)
    };
    assert_eq!(with("1033"), read(&good()).map(|list| list.revision));
    for bad in ["0", r#""1033""#, "true", "[]"] {
        assert_eq!(with(bad), Err(Refusal::Version), "{bad}");
    }
}

#[test]
fn ignored_fields_still_need_their_documented_type() {
    assert!(usable_with(r#","tls_only":true"#).is_ok());
    assert!(usable_with(r#","tls_only":false"#).is_ok());
    for bad in [r#","description":7"#, r#","dns":[]"#, r#","tls_only":1"#] {
        assert_eq!(usable_with(bad).err(), Some(Refusal::Type));
    }
    for (from, to, refusal) in [
        (r#""mmd":86400"#, r#""mmd":0"#, Refusal::Type),
        (r#""mmd":86400,"#, "", Refusal::Missing),
        (r#""url":"https:\/\/log.invalid\/","#, "", Refusal::Missing),
        (r#"["ct@log.invalid"]"#, "[7]", Refusal::Type),
    ] {
        let text = good();
        assert!(text.contains(from));
        assert_eq!(read(&text.replace(from, to)).err(), Some(refusal));
    }
}
