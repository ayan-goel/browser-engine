use super::*;
use engine::html::{self, ParseError};

#[test]
fn controls_apply_to_measured_samples_only() {
    assert_eq!(counts(&[]).unwrap(), (3, 20));
    assert_eq!(counts(&["0", "1"]).unwrap(), (0, 1));
    assert_eq!(counts(&["10", "100"]).unwrap(), (10, 100));
    for bad in [
        &["1"][..],
        &["1", "0"],
        &["-1", "5"],
        &["11", "3"],
        &["0", "101"],
    ] {
        assert!(counts(bad).is_err());
    }
}

#[test]
fn median_and_mad_resist_one_slow_sample() {
    assert_eq!(summary(&[2, 3, 1, 99, 2]), (2., 1.));
    assert_eq!(summary(&[9, 4, 1, 3]), (3.5, 1.5));
    assert_eq!(summary(&[42]), (42., 0.));
}

#[test]
fn only_compiled_cases_are_valid() {
    for unknown in ["", "999", "100001", "/tmp/file", "https://fixture.test"] {
        assert!(Fixture::load(unknown).is_err());
    }
}

#[test]
fn generated_sizes_include_the_document_and_implied_elements() {
    for size in [1_000, 10_000, 100_000] {
        let fixture = Fixture::load(&size.to_string()).unwrap();
        assert!(fixture.html.len() < 8 << 20);
        let doc = html::parse([fixture.html.as_bytes()], None).unwrap();
        assert_eq!(fixtures::nodes(&doc, |_| true), size);
        if size == 100_000 {
            let past = html::parse([fixture.html.as_bytes(), b"<br>"], None);
            assert_eq!(past.unwrap_err(), ParseError::Limit("nodes"));
        }
    }
}

#[test]
fn checked_pipeline_rejects_one_changed_channel() {
    let fixture = Fixture::load("1000").unwrap();
    let mut reference = None;
    let result = measure(&fixture, &mut reference).unwrap();
    assert_eq!(result.items, 994);
    assert_eq!(result.resize_nodes, 998);
    assert_eq!(result.ns[..6].iter().sum::<u128>(), result.ns[6]);
    reference.as_mut().unwrap()[0] ^= 1;
    assert!(measure(&fixture, &mut reference).is_err());
}

#[test]
fn pinned_documents_fit_and_reflow_with_real_fonts_and_images() {
    for name in ["index", "guide", "color"] {
        let fixture = Fixture::load(name).unwrap();
        let result = measure(&fixture, &mut None).unwrap();
        assert!(result.items > 0);
        assert!(result.narrow_height > result.height);
    }
}
