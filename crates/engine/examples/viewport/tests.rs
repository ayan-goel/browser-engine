use super::*;

#[test]
fn offset_moves_to_a_distinct_view_without_scrolling_past_the_end() {
    for (height, expected) in [(525.76, 45.), (736., 256.), (1000., 257.)] {
        assert_eq!(offset(height).unwrap(), expected);
    }
    for invalid in [f64::NAN, f64::INFINITY, 480., 480.9] {
        assert!(offset(invalid).is_err());
    }
}

#[test]
fn reject_identical_views_and_wrong_frames() {
    let mut left = vec![255; 1024 * 480 * 4];
    let mut right = left.clone();
    assert!(!changed(&left, &right));
    left[0] = 0;
    assert!(changed(&left, &right));
    right.pop();
    assert!(!changed(&left, &right));
}

#[test]
fn a_small_replay_compares_both_offsets_and_both_widths() {
    for name in ["index", "guide", "color", "1000"] {
        let fixture = Fixture::load(name).unwrap();
        let run = measure(&fixture, 2).unwrap();
        assert_eq!(run.samples.len(), 2);
        assert!(run.visits <= fixture.nodes && run.visits > 0);
        assert!(run.wide_items > 0 && run.narrow_items > 0);
    }
}
