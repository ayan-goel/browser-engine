use super::line_cases::{self, Reference};
use engine::css::Length;

#[test]
fn pinned_line_height() {
    let cases = line_cases::cases();
    assert_eq!(cases.len(), 31);
    let mut known = 0;
    let mut failures = 0;
    let mut improvements = 0;
    let mut skipped = 0;
    for case in &cases {
        // The prior value differs from every pixel reference and the parent's
        // normal height. A rejected input must also leave the next declaration intact.
        let page = format!(
            r#"<div style="width:100px;font-size:40px">
                 <div id="target" style="line-height:17px;line-height:{};width:73px"></div>
               </div>"#,
            case.input
        );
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
        // Unexpected passes also need review. An unsupported calculation
        // must leave precisely the prior height until its baseline changes.
        let actual = style.line_height;
        let gap = case.known_gap();
        if gap && actual == 17. {
            known += 1;
            println!("{id} known failure: expected {expected}px, got {actual}px");
        } else if actual != expected {
            failures += 1;
            println!("{id} unexpected result: reference {expected}px, got {actual}px");
        } else if gap {
            improvements += 1;
            println!("{id} unexpected pass: got {actual}px");
        }
    }
    println!(
        "CSS line-height vectors: selected={}, passed={}, known failures={known}, \
         unexpected failures={failures}, unexpected passes={improvements}, skipped={skipped}",
        cases.len(),
        cases.len() - known - failures - improvements - skipped
    );
    assert_eq!(skipped, 1);
    assert_eq!((failures, improvements), (0, 0));
    assert_eq!(known, 3);
}
