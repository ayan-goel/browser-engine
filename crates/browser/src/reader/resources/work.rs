use super::*;
use std::cell::Cell;

// These checks run the actual worker synchronously. Per-thread counts keep
// concurrent tests out of the totals and never affect navigation decisions.
thread_local! {
    pub(super) static CASCADES: Cell<usize> = const { Cell::new(0) };
    pub(super) static DECODES: Cell<usize> = const { Cell::new(0) };
    pub(super) static LAYOUTS: Cell<usize> = const { Cell::new(0) };
}

fn measure(text: &str, font: Font) -> f64 {
    text.len() as f64 * font.size * 0.5
}

fn work(reader: &mut Reader, command: &str) -> [usize; 4] {
    let before = reader.navigation_counts().0;
    CASCADES.set(0);
    DECODES.set(0);
    LAYOUTS.set(0);
    reader.event(command, 0., 0., &measure);
    assert!(reader.snapshot().error.is_none());
    [
        reader.navigation_counts().0 - before,
        CASCADES.get(),
        DECODES.get(),
        LAYOUTS.get(),
    ]
}

const FRESH_COLOR: [usize; 4] = [1, 1, 3, 1];
const FRESH_PLAIN: [usize; 4] = [1, 0, 0, 1];
const RESTORED: [usize; 4] = [1, 0, 0, 0];

#[test]
fn color_round_trips_save_cascade_decode_and_layout_in_either_direction() {
    let mut reader = Reader::new().unwrap();
    reader.event("resize", 320., 200., &measure);
    assert_eq!(work(&mut reader, "open:color.html"), FRESH_COLOR);
    let original = [0, 1, 2].map(|i| reader.images().get(i).unwrap().rgba.as_ptr());
    for (away, expected, back) in [
        ("back", RESTORED, "forward"),
        ("open:guide.html", FRESH_PLAIN, "back"),
    ] {
        assert_eq!(work(&mut reader, away), expected);
        assert_eq!(work(&mut reader, back), RESTORED);
        for (i, pointer) in original.iter().enumerate() {
            assert_eq!(reader.images().get(i).unwrap().rgba.as_ptr(), *pointer);
        }
    }
    assert_eq!(work(&mut reader, "forward"), RESTORED);
    reader.event("resize", 640., 200., &measure);
    assert_eq!(work(&mut reader, "back"), [1, 0, 0, 1]);
    assert_eq!(work(&mut reader, "reload"), FRESH_COLOR);
    assert!(reader.snapshot().can_forward);
}

#[test]
fn a_second_step_misses_and_a_fragment_commit_evicts_the_slot() {
    let mut reader = Reader::new().unwrap();
    reader.event("resize", 320., 200., &measure);
    for cmd in ["open:color.html", "open:guide.html", "home"] {
        work(&mut reader, cmd);
    }
    assert_eq!(work(&mut reader, "back"), RESTORED);
    assert_eq!(work(&mut reader, "back"), FRESH_COLOR);
    assert_eq!(work(&mut reader, "forward"), RESTORED);
    assert_eq!(work(&mut reader, "open:#top"), [0; 4]);
    assert!(!reader.snapshot().can_forward);
    assert_eq!(work(&mut reader, "back"), [0; 4]);
    assert_eq!(work(&mut reader, "back"), FRESH_COLOR);
    assert_eq!(work(&mut reader, "open:guide.html"), FRESH_PLAIN);
    assert_eq!(work(&mut reader, "open:color.html"), FRESH_COLOR);
}
