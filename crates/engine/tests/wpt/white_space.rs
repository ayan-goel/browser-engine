#[path = "white_space_cases.rs"]
mod white_space_cases;

use engine::css::{Length, WhiteSpace};

#[test]
fn pinned_white_space() {
    let cases = white_space_cases::cases();
    let mut passed = 0;
    let mut failures = 0;
    let mut known = 0;
    let mut improvements = 0;
    for case in &cases {
        let prior = ["normal", "pre", "nowrap", "pre-line", "pre-wrap"];
        // Each reference must override every prior state. A dropped declaration
        // can agree with one of them, even when the input is a shorthand.
        let actual = prior.map(|value| {
            let page = format!(
                r#"<div id="target" style="white-space:{value};white-space:{};width:73px"></div>"#,
                case.input
            );
            let style = super::target_style(&page);
            assert_eq!(style.width(), Length::Px(73.), "{case:?}");
            match style.white_space {
                WhiteSpace::Normal => "normal",
                WhiteSpace::Pre => "pre",
                WhiteSpace::NoWrap => "nowrap",
                WhiteSpace::PreLine => "pre-line",
                WhiteSpace::PreWrap => "pre-wrap",
            }
        });
        let expected = case.reference.map_or(prior, |keyword| [keyword; 5]);
        let id = format!("{}:{} white-space:{}", case.file, case.line, case.input);
        match (case.known_gap(), actual) {
            (true, state) if state == prior => {
                known += 1;
                println!(
                    "{id} known failure: expected {}, retained all five controls",
                    expected[0]
                );
            }
            (true, state) if state == expected => {
                improvements += 1;
                println!("{id} unexpected pass: got {actual:?}");
            }
            (false, state) if state == expected => passed += 1,
            _ => {
                failures += 1;
                println!("{id} expected {expected:?}, got {actual:?}");
            }
        }
    }
    println!(
        "CSS white-space vectors: selected={}, passed={passed}, known failures={known}, \
         unexpected failures={failures}, unexpected passes={improvements}, skipped=0",
        cases.len()
    );
    assert_eq!((failures, improvements), (0, 0));
    assert_eq!((passed, known), (43, 29));
}
