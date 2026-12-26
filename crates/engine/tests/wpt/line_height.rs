use super::line_cases::{self, Reference};
use engine::css::{Computed, Length, LineHeight};

const SOURCE: &str = include_str!("../../../../tests/wpt/line-height-computed.html");
const TARGET: &str = r#"<div id="target">"#;

fn observe(source: &str, declarations: &str) -> Computed {
    // Keep the container and inert scripts in the pinned document. A rejected
    // input must leave the next declaration intact.
    let page = source.replace(
        TARGET,
        &format!(r#"<div id="target" style="{declarations};width:73px">"#),
    );
    let style = super::target_style(&page);
    assert_eq!(style.font.size, 40., "{declarations}");
    assert_eq!(style.width(), Length::Px(73.), "{declarations}");
    style
}

fn check_normal(input: &str) {
    // An implementation that always inherits would pass with the original
    // parent. Change its height only in controls, keeping all pixels equal.
    let container = r#"<div id="container">"#;
    assert_eq!(SOURCE.matches(container).count(), 1);
    let control = SOURCE.replace(container, r#"<div id="container" style="line-height:1.2">"#);
    for (prior, expected) in [
        ("1.2", LineHeight::Factor(1.2)),
        ("48px", LineHeight::Px(48.)),
    ] {
        let declarations = format!("line-height:{prior}");
        let before = observe(&control, &declarations);
        assert_eq!(before.computed_line_height(), expected);
        assert_eq!(before.line_height, 48.);
        let after = observe(&control, &format!("{declarations};line-height:{input}"));
        assert_eq!(after.computed_line_height(), LineHeight::Normal);
        // 36 px above the baseline, 9 below and a gap of 2.
        assert_eq!(after.line_height, 47.);
    }
}

#[test]
fn pinned_line_height() {
    let cases = line_cases::cases();
    assert_eq!(cases.len(), 31);
    assert_eq!(SOURCE.matches(TARGET).count(), 1);
    assert_eq!(
        SOURCE.lines().nth(23),
        Some(r#"test_computed_value("line-height", "normal");"#)
    );
    let mut failures = 0;
    let mut keywords = 0;
    for case in &cases {
        case.check_calculation();
        let style = observe(
            SOURCE,
            &format!("line-height:17px;line-height:{}", case.input),
        );
        let id = format!("{}:{} line-height:{}", case.file, case.line, case.input);
        let expected = match case.reference {
            Reference::Invalid => 17.,
            Reference::Pixels(px) => px,
            Reference::NormalKeyword => {
                assert_eq!((case.file, case.line), ("line-height-computed.html", 24));
                assert_eq!(style.computed_line_height(), LineHeight::Normal, "{id}");
                check_normal(case.input);
                keywords += 1;
                47.
            }
        };
        let actual = style.line_height;
        if actual != expected {
            failures += 1;
            println!("{id} unexpected result: reference {expected}px, got {actual}px");
        }
    }
    println!(
        "CSS line-height vectors: selected={}, passed={}, known failures=0, \
         unexpected failures={failures}, skipped=0",
        cases.len(),
        cases.len() - failures
    );
    assert_eq!(keywords, 1);
    assert_eq!(failures, 0);
}
