use super::*;

const NOW: u64 = 1_798_761_600_000;

pub(super) fn item(id: &str, parent: Option<&str>, at: u64) -> String {
    let kind = parent
        .map(|id| format!(r#""parent":"{id}","incremental":true"#))
        .unwrap_or_else(|| r#""incremental":false"#.to_owned());
    let hash = hash(id.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let length = id.len();
    format!(
        r#"{{"id":"{id}","attachment":{{"hash":"{hash}","size":{length},"location":"security-state-workspace/cert-revocations/{id}.filter"}},"last_modified":{at},"channel":"default","effectiveTimestamp":{at},{kind}}}"#
    )
}

fn build(input: &[String], at: u64) -> Result<Manifest> {
    let raw = format!("[{}]", input.join(","));
    let (data, encoded) = canonical::collection(raw.as_bytes(), at)?;
    Manifest::checked(data, at, hash(&encoded), NOW)
}

#[test]
fn canonical_order_matches_remote_settings() {
    let raw=br#" [ {"last_modified":42,"id":"b","nested":{"z":"a\/b","a":true}}, {"id":"a","last_modified":41} ] "#;
    let (_, message) = canonical::collection(raw, 1337).unwrap();
    assert_eq!(message,br#"{"collection":"security-state/cert-revocations","data":[{"id":"a","last_modified":41},{"id":"b","last_modified":42,"nested":{"a":true,"z":"a/b"}}],"last_modified":"1337"}"#);
    for raw in [
        r#"[{"id":"a","last_modified":1},{"id":"a","last_modified":1}]"#,
        r#"[{"id":"a","last_modified":42,"deleted":true}]"#,
        r#"[{"id":"a","\u0069d":"a","last_modified":42}]"#,
        r#"[{"id":"a","last_modified":1338}]"#,
        r#"[{"id":"a","last_modified":42,"value":1.1}]"#,
    ] {
        assert!(canonical::collection(raw.as_bytes(), 1337).is_err());
    }
}

#[test]
fn order_is_by_ancestry_and_all_files_are_required() {
    let root = item("z", None, NOW - 100);
    let delta = item("a", Some("z"), NOW - 50);
    let final_update = item("b", Some("a"), NOW - 20);
    let set = build(&[delta, root, final_update], NOW).unwrap();
    assert_eq!(set.files().len(), 3);
    assert!(set.files()[0].location().ends_with("z.filter"));
    assert!(set.match_files(&[b"z", b"a", b"b"]).is_ok());
    for bad in [
        vec![b"z".as_slice()],
        vec![b"z", b"b", b"a"],
        vec![b"z", b"a", b"x"],
        vec![b"z", b"a", b"b", b"c"],
    ] {
        assert!(set.match_files(&bad).is_err());
    }
}

#[test]
fn no_branch_loop_gap_future_record_or_repeated_full() {
    let root = item("start", None, NOW - 500);
    let delta = item("a", Some("start"), NOW - 40);
    for extra in [
        item("b", None, NOW - 20),
        item("b", Some("other"), NOW - 20),
        item("b", Some("start"), NOW - 20),
        item("b", Some("b"), NOW - 20),
        item("b", Some("a"), NOW - 130),
        item("b", Some("a"), NOW + 1),
    ] {
        assert!(build(&[root.clone(), delta.clone(), extra], NOW).is_err());
    }
    assert!(build(&[delta], NOW).is_err());
    assert!(build(&[root.replace("security-state-workspace/", "../")], NOW).is_err());
}

#[test]
fn reject_replay_or_same_revision_with_different_content() {
    let old = build(&[item("a", None, NOW - 500)], NOW - 100).unwrap();
    let late = build(&[item("b", None, NOW - 20)], NOW).unwrap();
    let conflict = build(&[item("c", None, NOW - 20)], NOW).unwrap();
    assert!(late.follows(&old));
    assert!(late.follows(&late));
    assert!(!old.follows(&late));
    assert!(!conflict.follows(&late));
    assert!(
        !build(&[item("d", None, NOW - 501)], NOW)
            .unwrap()
            .follows(&old)
    );
    let stale = NOW - 86_400_000;
    assert!(build(&[item("e", None, stale)], stale).is_err());
}

#[test]
fn a_later_signature_cannot_drop_an_intermediate_update() {
    let root = item("root", None, NOW - 500);
    let first = item("first", Some("root"), NOW - 400);
    let next = item("second", Some("first"), NOW - 300);
    let old = build(&[root.clone(), first.clone()], NOW - 390).unwrap();
    let complete = build(&[root.clone(), first, next], NOW).unwrap();
    let fork = build(&[root, item("fork", Some("root"), NOW - 100)], NOW).unwrap();
    assert!(complete.follows(&old));
    assert!(!fork.follows(&old));
    assert!(complete.fresh(NOW - 1).is_err());
    assert!(complete.fresh(NOW + DAY_MS - 300).is_err());
}

#[test]
fn selection_cannot_omit_other_channels_from_the_signature() {
    let normal = item("a", None, NOW - 10);
    let other = item("b", None, NOW - 20).replace("default", "compat");
    let set = build(&[normal.clone(), other], NOW).unwrap();
    assert_eq!(set.files().len(), 1);
    let stripped = build(&[normal], NOW).unwrap();
    assert!(!stripped.follows(&set));
}
