//! Size limits on collapsed boxes subtract the shared border that is
//! actually used. The declared border would shrink the contents twice.
use super::controls::{equal, pixels};
use super::*;

const COLLAPSE: &str = "<style>table{border-collapse:collapse;background:none}\
    td{height:10px;border:2px solid blue}table,td{box-sizing:border-box}</style>";

fn same(limited: &str, fixed: &str) {
    for width in [160, 1024] {
        let draw = |html: &str| {
            let page = format!("{COLLAPSE}{html}");
            pixels(&render(&page, width as f64), width, 60)
        };
        assert!(draw(limited) == draw(fixed), "{limited}");
    }
}

#[test]
fn a_cell_minimum_keeps_half_of_each_shared_line() {
    // The cell is 40 px across its inner halves. The table adds the rest.
    equal(
        &format!("{COLLAPSE}<table><tr><td style='min-width:40px;height:12px'></td></tr></table>"),
        &[(0, 0, 42, 14, "blue"), (2, 2, 38, 10, "white")],
    );
    same(
        "<table><tr><td style='min-width:40px'></td></tr></table>",
        "<table><tr><td style='width:40px'></td></tr></table>",
    );
}

#[test]
fn table_limits_measure_the_collapsed_frame() {
    let table = |style: &str| format!("<table style='{style}'><tr><td></td></tr></table>");
    same(&table("width:90px;max-width:60px"), &table("width:60px"));
    same(&table("width:20px;min-width:60px"), &table("width:60px"));
    same(&table("height:20px;min-height:50px"), &table("height:50px"));
}
