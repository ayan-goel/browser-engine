#[path = "../../tests/wpt/display_cases.rs"]
mod display_cases;

use display_cases::Reference;

#[test]
fn pinned_display_declarations_before_cascade() {
    let mut accepted = 0;
    let mut invalid = 0;
    let mut known = 0;
    for case in display_cases::cases() {
        let expected = match case.reference {
            Reference::AffectedBy(_) => continue,
            Reference::Invalid => {
                invalid += 1;
                0
            }
            Reference::Keyword(_) if case.known_gap() => {
                known += 1;
                0
            }
            Reference::Keyword(_) => {
                accepted += 1;
                1
            }
        };
        // A new parse result needs review even if the cascade still drops it.
        let css = format!("display:{}", case.input);
        let count = super::declaration::declarations(&css).len();
        assert_eq!(count, expected, "{}:{} {css}", case.file, case.line);
    }
    assert_eq!((accepted, invalid, known), (6, 55, 210));
}
