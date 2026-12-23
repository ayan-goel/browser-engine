#[path = "display_cases.rs"]
mod display_cases;

use display_cases::Reference;
use engine::css::{Display, Length};

#[test]
fn pinned_display() {
    let cases = display_cases::cases();
    let mut passed = 0;
    let mut skipped = 0;
    let mut failures = 0;
    for case in &cases {
        let id = format!("{}:{}", case.file, case.line);
        let fallback = ["none", "inline"];
        let expected = match case.reference {
            Reference::AffectedBy("float") => {
                float::affected(case.input);
                passed += 1;
                continue;
            }
            Reference::AffectedBy(property) => {
                println!(
                    "{id} skipped: {property}:{} requires blockification",
                    case.input
                );
                skipped += 1;
                continue;
            }
            Reference::Invalid => fallback,
            Reference::Keyword(keyword) => [keyword; 2],
        };

        // A single fallback can match a reference or mask a partial parse.
        // Each accepted value must override both controls identically.
        let actual = fallback.map(|prior| {
            let page = format!(
                r#"<div id="target" style="display:{prior};display:{};width:73px"></div>"#,
                case.input
            );
            let style = super::target_style(&page);
            assert_eq!(style.width(), Length::Px(73.), "{id}");
            match style.display {
                Display::ListItem => "list-item",
                Display::FlowRoot => "flow-root",
                Display::FlowRootListItem => "flow-root list-item",
                Display::RunIn => "run-in",
                Display::RunInListItem => "run-in list-item",
                Display::Grid => "grid",
                Display::InlineGrid => "inline-grid",
                Display::RunInGrid => "run-in grid",
                Display::InlineTable => "inline-table",
                Display::TableColumn => "table-column",
                Display::TableColumnGroup => "table-column-group",
                Display::TableCaption => "table-caption",
                Display::RunInTable => "run-in table",
                Display::Flex => "flex",
                Display::InlineFlex => "inline-flex",
                Display::RunInFlex => "run-in flex",
                Display::Table => "table",
                Display::TableCell => "table-cell",
                Display::TableRow => "table-row",
                Display::TableRowGroup => "table-row-group",
                Display::TableHeaderGroup => "table-header-group",
                Display::TableFooterGroup => "table-footer-group",
                Display::Ruby => "ruby",
                Display::RubyBase => "ruby-base",
                Display::RubyText => "ruby-text",
                Display::BlockRuby => "block ruby",
                Display::RunInRuby => "run-in ruby",
                Display::InlineBlock => "inline-block",
                Display::InlineFlowRootListItem => "inline flow-root list-item",
                Display::RunInFlowRoot => "run-in flow-root",
                Display::RunInFlowRootListItem => "run-in flow-root list-item",
                Display::Block => "block",
                Display::Inline => "inline",
                Display::InlineListItem => "inline list-item",
                Display::None => "none",
                Display::Contents => "contents",
            }
        });
        if actual != expected {
            println!(
                "{id} display:{} expected {expected:?}, got {actual:?}",
                case.input
            );
            failures += 1;
        } else {
            passed += 1;
        }
    }
    println!(
        "CSS display vectors: selected={}, passed={passed}, \
         unexpected failures={failures}, skipped={skipped}",
        cases.len()
    );
    assert_eq!(failures, 0);
    assert_eq!((passed, skipped), (273, 2));
}

#[path = "float.rs"]
mod float;
