//! Only the locally reviewed schema can give the state version its meaning.
use super::super::json::Fault;
use super::*;

#[test]
fn schema_identity_is_exact_and_required() {
    let source = good();
    assert_eq!(judge(&source), Ok(()));
    let member = r#""$schema":"https://valid.apple.com/ct/log_list/schema_versions/log_list_schema_v5.json","#;
    assert!(source.contains(member));
    for altered in [
        member.replace("v5.json", "v6.json"),
        member.replace("https:", "http:"),
        member.replace("v5.json", "v5.json?query"),
        member.replace(
            "schema_versions/log_list_schema_v5",
            "current_log_list_schema",
        ),
        member.replace("valid.apple.com", "valid.apple.com.invalid"),
        String::from(r#""$schema":42,"#),
        String::new(),
    ] {
        assert!(read(&source.replace(member, &altered)).is_err());
    }
    let duplicate = format!(r#"{member}"\u0024schema":"other","#);
    assert_eq!(
        read(&source.replace(member, &duplicate)).err(),
        Some(Refusal::Json(Fault::Duplicate))
    );
    assert_eq!(
        read(&source.replace(r#""assetVersionV2":99,"#, "")).err(),
        Some(Refusal::Missing)
    );
}

#[test]
fn every_state_needs_a_positive_version_no_later_than_its_list() {
    let source = good();
    let version = r#""version":"42","#;
    assert_eq!(source.matches(version).count(), 2);
    for state in [
        "qualified",
        "usable",
        "pending",
        "retired",
        "rejected",
        "readonly",
    ] {
        let text = source.replace("usable", state);
        let with = |s: &str| read(&text.replacen(version, s, 1)).err();
        assert_eq!(with(""), Some(Refusal::Missing));
        for valid in ["1", "42", "525"] {
            assert_eq!(with(&format!(r#""version":"{valid}","#)), None);
        }
        for invalid in [
            r#""526""#,
            r#""0""#,
            r#""01""#,
            r#""+1""#,
            r#"" 2""#,
            r#""""#,
            r#""9223372036854775808""#,
            "1",
            "true",
            "{}",
        ] {
            assert!(
                with(&format!(r#""version":{invalid},"#)).is_some(),
                "{state} {invalid}"
            );
        }
        assert_eq!(
            with(r#""version":"1","ver\u0073ion":"2","#),
            Some(Refusal::Json(Fault::Duplicate))
        );
    }
}

#[test]
fn a_later_state_invalidates_the_whole_list_even_if_it_earns_no_credit() {
    let source = good().replace(r#""version":"525""#, r#""version":"41""#);
    assert_eq!(read(&source).err(), Some(Refusal::Version));
    let keys = config(VECTOR.keys);
    let second = usable(&keys[1])
        .replace(r#""version":"42""#, r#""version":"526""#)
        .replace("usable", "rejected");
    let text = document(&[operator("One", &[usable(&keys[0]), second])]);
    assert_eq!(read(&text).err(), Some(Refusal::Version));
}

#[test]
fn the_newer_counter_is_checked_and_decides_nothing() {
    let with = |value: &str| {
        let member = format!(r#""assetVersionV2":{value}"#);
        read(&good().replace(r#""assetVersionV2":99"#, &member)).map(|list| list.revision)
    };
    assert_eq!(with("1033"), read(&good()).map(|list| list.revision));
    for bad in ["0", r#""1033""#, "true", "[]"] {
        assert_eq!(with(bad), Err(Refusal::Version), "{bad}");
    }
}
