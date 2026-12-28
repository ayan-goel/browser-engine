//! Every list here is synthetic. The keys come from the pinned test vectors,
//! and no operator, state or date describes a real log.
use super::super::tests::{AMAZON, VECTOR, config, spki};
use super::*;
use crate::certificate::transparency::{self, Failure};

pub(in crate::certificate) mod build;
mod entries;
mod reader;
mod revisions;

use build::{document, log, operator, usable};

// Later than every date in the synthetic lists.
const CHECKED: u64 = VECTOR.at;
const SINCE: &str = r#"{"version":"42","timestamp":"2025-06-01T00:00:00Z"}"#;

fn read(text: &str) -> Result<List, Refusal> {
    List::read(text.as_bytes(), CHECKED)
}

fn snapshot(text: &str) -> Result<Snapshot, Refusal> {
    read(text)?.snapshot(Verified::Fixture)
}

/// Two logs under two operators, enough for the vector's leaf.
fn good() -> String {
    let keys = config(VECTOR.keys);
    let entries = [usable(&keys[0]), usable(&keys[1])];
    document(&[
        operator("One", &entries[..1]),
        operator("Two", &entries[1..]),
    ])
}

fn judge(text: &str) -> Result<(), Failure> {
    transparency::check(
        VECTOR.leaf,
        &spki(VECTOR.issuer),
        &snapshot(text).unwrap(),
        VECTOR.at,
    )
}

#[test]
fn a_documented_list_reaches_the_verifier() {
    assert_eq!(judge(&good()), Ok(()));
    let list = read(&good()).unwrap();
    let revision = Revision {
        version: 525,
        asset_version: 33,
    };
    assert_eq!(list.revision, revision);
    let operators: Vec<_> = list.logs.iter().map(|(operator, _)| *operator).collect();
    assert_eq!(operators, [Some(0), Some(1)]);

    // The same logs under one operator no longer suffice.
    let keys = config(VECTOR.keys);
    let entries = [usable(&keys[0]), usable(&keys[1])];
    let single = document(&[operator("One", &entries)]);
    assert_eq!(judge(&single), Err(Failure::OneOperator));
}

#[test]
fn both_versions_are_required_in_one_spelling() {
    let with = |version: &str, asset: &str| {
        let text = good().replace(r#""525""#, version);
        read(&text.replace(
            r#""assetVersion":33"#,
            &format!(r#""assetVersion":{asset}"#),
        ))
        .map(|list| list.revision.version)
    };
    assert_eq!(with(r#""525""#, "33"), Ok(525));
    assert_eq!(with("525", "33"), Ok(525));
    for bad in [
        "0",
        r#""0""#,
        r#""0525""#,
        r#""5.25""#,
        r#"" 525""#,
        r#""""#,
        r#""+5""#,
        "[]",
    ] {
        assert_eq!(with(bad, "33"), Err(Refusal::Version), "{bad}");
    }
    for bad in ["0", r#""33""#, "[]"] {
        assert_eq!(with(r#""525""#, bad), Err(Refusal::Version), "{bad}");
    }
    let unnumbered = good().replace(r#""assetVersion":33,"#, "");
    assert_eq!(read(&unnumbered).err(), Some(Refusal::Missing));
}

#[test]
fn neither_version_may_fall() {
    let revision = |version, asset_version| Revision {
        version,
        asset_version,
    };
    let floor = revision(525, 33);
    for good in [floor, revision(526, 33), revision(525, 34)] {
        assert!(good.reaches(floor));
    }
    for bad in [revision(524, 99), revision(999, 32), revision(524, 32)] {
        assert!(!bad.reaches(floor));
    }
}

#[test]
fn operator_names_are_distinct_and_printable() {
    let keys = config(VECTOR.keys);
    let pair = |first: &str, second: &str| {
        read(&document(&[
            operator(first, &[usable(&keys[0])]),
            operator(second, &[usable(&keys[1])]),
        ]))
        .err()
    };
    assert_eq!(pair("One", "Two"), None);
    for (first, second) in [
        ("One", "One"),
        ("One", "ONE"),
        ("", "Two"),
        ("One ", "Two"),
        ("a\\u0000", "b"),
    ] {
        assert_eq!(pair(first, second), Some(Refusal::Operator));
    }
}

#[test]
fn the_set_refuses_no_logs_too_many_logs_and_repeated_keys() {
    let keys = config(VECTOR.keys);
    for operators in [vec![], vec![operator("One", &[])]] {
        assert_eq!(snapshot(&document(&operators)).err(), Some(Refusal::Logs));
    }
    // A second record for one key could carry the state that disqualifies it.
    let rejected = log(&keys[0], &format!(r#"{{"rejected":{SINCE}}}"#), "");
    let repeated = [
        operator("One", &[usable(&keys[0])]),
        operator("Two", &[rejected]),
    ];
    assert_eq!(snapshot(&document(&repeated)).err(), Some(Refusal::Logs));

    let distinct: Vec<_> = (0..513u16)
        .map(|index| usable(&[&keys[0][..89], &index.to_be_bytes()].concat()))
        .collect();
    let (first, rest) = distinct.split_at(256);
    let full = document(&[operator("One", first), operator("Two", &rest[..256])]);
    assert!(snapshot(&full).is_ok());
    let over = document(&[operator("One", first), operator("Two", rest)]);
    assert_eq!(snapshot(&over).err(), Some(Refusal::Logs));
}

#[test]
fn an_unknown_field_is_refused_at_every_level() {
    let keys = config(VECTOR.keys);
    let detailed = log(
        &keys[0],
        &format!(
            r#"{{"readonly":{{"version":"42","timestamp":"2025-06-01T00:00:00Z","final_tree_head":{{"sha256_root_hash":"{}","tree_size":7}}}}}}"#,
            build::base64(&[7; 32]),
        ),
        concat!(
            r#","description":"d","dns":"log.invalid","log_type":"prod""#,
            r#","temporal_interval":{"start_inclusive":"2026-01-01T00:00:00Z","end_exclusive":"2028-01-01T00:00:00Z"}"#,
            r#","previous_operators":[{"name":"Old","end_time":"2025-01-01T00:00:00Z"}]"#,
        ),
    );
    let text = document(&[operator("One", &[detailed])]);
    assert!(read(&text).is_ok());
    // Insert one extra member into each object in turn.
    let objects: Vec<_> = text
        .match_indices('{')
        .map(|(index, _)| index + 1)
        .collect();
    assert_eq!(objects.len(), 8);
    for index in objects {
        let mut changed = text.clone();
        changed.insert_str(index, r#""comment":"x","#);
        // The state object holds one member, so there it is a second state.
        let refusal = read(&changed).err().unwrap();
        assert!(matches!(refusal, Refusal::Undocumented | Refusal::State));
    }
}

#[test]
fn an_unsupported_key_algorithm_refuses_the_list() {
    let keys = config(AMAZON.keys);
    // Change the curve identifier to one no log may use.
    let mut key = keys[0].clone();
    key[22] ^= 1;
    let entries = [usable(&keys[1]), usable(&key)];
    let text = document(&[operator("One", &entries)]);
    assert_eq!(snapshot(&text).err(), Some(Refusal::Logs));
}
