use super::line_cases::{self, Reference};
use engine::css::Length;

#[test]
fn pinned_line_height() {
    let cases = line_cases::cases();
    assert_eq!(cases.len(), 31);
    let source = include_str!("../../../../tests/wpt/line-height-computed.html");
    let target = r#"<div id="target">"#;
    assert_eq!(source.matches(target).count(), 1);
    let mut failures = 0;
    let mut skipped = 0;
    for case in &cases {
        // The prior value differs from every pixel reference and the parent's
        // normal height. A rejected input must also leave the next declaration intact.
        // Keep the pinned container rule and ancestry. The parser treats
        // script elements as inert text, and no external sheet is allowed.
        let page = source.replace(
            target,
            &format!(
                r#"<div id="target" style="line-height:17px;line-height:{};width:73px">"#,
                case.input
            ),
        );
        case.check_calculation();
        let style = super::target_style(&page);
        let id = format!("{}:{} line-height:{}", case.file, case.line, case.input);
        assert_eq!(style.font.size, 40., "{id}");
        assert_eq!(style.width(), Length::Px(73.), "{id}");
        let expected = match case.reference {
            Reference::Invalid => 17.,
            Reference::Pixels(px) => px,
            Reference::NormalKeyword => {
                assert_eq!((case.file, case.line), ("line-height-computed.html", 24));
                skipped += 1;
                println!("{id} skipped: computed style exposes pixels only");
                continue;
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
         unexpected failures={failures}, skipped={skipped}",
        cases.len(),
        cases.len() - failures - skipped
    );
    assert_eq!(skipped, 1);
    assert_eq!(failures, 0);
}
