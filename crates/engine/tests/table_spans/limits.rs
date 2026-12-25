//! Declared spans are untrusted. Exercise the clamps and the shared budget.
use super::*;

fn position(scene: &Scene, text: &str) -> (f64, f64) {
    let run = scene.runs.iter().find(|r| r.text == text).unwrap();
    (run.x, run.y)
}

#[test]
fn column_count_stops_at_one_thousand() {
    // The marker follows a span of `declared` over single-column cells.
    let page = |declared: usize| {
        let cells = "<td style='width:1px'></td>".repeat(1002);
        render(
            &format!(
                "<table><tr><td colspan={declared}></td><td>X</td></tr><tr>{cells}</tr></table>"
            ),
            2000.,
        )
    };
    // The X column is 10 px wide and its own left edge counts the span.
    for (declared, columns) in [(999, 999.), (1000, 1000.), (1001, 1000.), (65535, 1000.)] {
        assert_eq!(position(&page(declared), "X"), (columns, 0.), "{declared}");
    }
}

#[test]
fn shared_budget_leaves_later_cells_unspanned_and_recovers() {
    // Each table covers 1,000 columns in 10 rows, using 9,999 extra slots.
    // Six fit within 65,536. The seventh would exceed it.
    let rows = "<tr><td>R</td></tr>".repeat(9);
    let block =
        format!("<table><tr><td colspan=1000 rowspan=10>W</td><td>E</td></tr>{rows}</table>");
    let last = "<table><tr><td rowspan=2>S</td><td>T</td></tr><tr><td>U</td></tr></table>";
    let ends = |count: usize| {
        let scene = render(&format!("{}{last}", block.repeat(count)), 320.);
        let r = scene
            .runs
            .iter()
            .filter(|r| r.text == "R")
            .next_back()
            .unwrap()
            .x;
        (r, position(&scene, "U").0)
    };
    // Rows beside a spanning cell start in the second column.
    assert_eq!(ends(6), (10., 10.));
    // An unspanned first cell leaves the first column free. A small span
    // after the refusal still fits in the unused remainder.
    assert_eq!(ends(7), (0., 10.));
    assert_eq!(ends(6), (10., 10.));
}

#[test]
fn ordinary_cells_do_not_consume_the_budget() {
    let rows = "<tr><td>A</td><td>B</td></tr>".repeat(200);
    let source = format!("<table>{rows}<tr><td colspan=2>CCCC</td></tr></table>");
    let scene = render(&source, 320.);
    assert_eq!(scene.height, 201. * 20.);
    assert_eq!(position(&scene, "B"), (20., 0.));
}

#[test]
fn deep_nested_spans_replay_exactly() {
    let page = |depth: usize| {
        render(
            &format!(
                "{}<table><tr><td rowspan=3 colspan=7>AB</td><td>C</td></tr><tr><td>D</td></tr></table>{}",
                "<table><tr><td rowspan=0 colspan=1000>".repeat(depth),
                "</td></tr></table>".repeat(depth)
            ),
            320.,
        )
    };
    let single = page(1);
    // Four levels per table, with the implied row group, plus html, body
    // and the inner table stay below the parser's 256-level ceiling.
    let deep = page(62);
    assert_eq!(single.runs, deep.runs);
    assert_eq!(single.height, deep.height);
    assert_eq!(position(&deep, "D"), (20., 20.));
}
