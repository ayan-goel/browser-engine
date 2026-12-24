//! One observation is every pixel of one collapsed table at two widths.
//! Expected frames are painted blocks at coordinates worked out by hand.
use super::controls::{blocks, equal, pixels};
use super::*;

type Stripe = (i32, i32, i32, i32, &'static str);

const COLLAPSE: &str = "<style>table{border-collapse:collapse;background:none}\
    td{width:10px;height:10px}.b{border:2px solid blue}</style>";

// Each border straddles its grid line. The smaller half of an odd width
// lies above or to the left. Contents are 10 px squares throughout.
const CASES: [(&str, &str, &[Stripe]); 18] = [
    (
        "hairlines",
        "<style>td{border:1px solid blue}</style><table><tr><td></td><td></td></tr><tr><td></td><td></td></tr></table>",
        &[
            (0, 0, 23, 23, "blue"),
            (1, 1, 10, 10, "white"),
            (12, 1, 10, 10, "white"),
            (1, 12, 10, 10, "white"),
            (12, 12, 10, 10, "white"),
        ],
    ),
    (
        "two pixels",
        "<table><tr><td class=b></td><td class=b></td></tr><tr><td class=b></td><td class=b></td></tr></table>",
        &[
            (0, 0, 26, 26, "blue"),
            (2, 2, 10, 10, "white"),
            (14, 2, 10, 10, "white"),
            (2, 14, 10, 10, "white"),
            (14, 14, 10, 10, "white"),
        ],
    ),
    (
        "wider wins",
        "<table><tr><td class=b></td><td style='border:4px solid lime'></td></tr></table>",
        &[
            (0, 1, 14, 16, "blue"),
            (2, 3, 10, 12, "white"),
            (12, 0, 18, 18, "lime"),
            (16, 4, 10, 10, "white"),
        ],
    ),
    (
        "none loses",
        "<table><tr><td style='border:9px none red'></td><td class=b></td></tr></table>",
        &[(10, 0, 14, 14, "blue"), (12, 2, 10, 10, "white")],
    ),
    (
        "cell before table",
        "<table style='border:2px solid lime'><tr><td class=b></td></tr></table>",
        &[(0, 0, 14, 14, "blue"), (2, 2, 10, 10, "white")],
    ),
    (
        "table frame",
        "<table style='border:4px solid lime'><tr><td></td><td></td></tr></table>",
        &[(0, 0, 28, 18, "lime"), (4, 4, 20, 10, "white")],
    ),
    (
        "row border",
        "<table><tr class=b><td></td><td></td></tr></table>",
        &[(0, 0, 24, 14, "blue"), (2, 2, 20, 10, "white")],
    ),
    (
        "left cell wins a tie",
        "<table><tr><td class=b></td><td style='border:2px solid lime'></td></tr></table>",
        &[
            (0, 0, 14, 14, "blue"),
            (2, 2, 10, 10, "white"),
            (14, 0, 12, 14, "lime"),
            (14, 2, 10, 10, "white"),
        ],
    ),
    (
        "group border",
        "<table><tbody style='border-bottom:2px solid blue'><tr><td></td></tr></tbody><tbody><tr><td></td></tr></tbody></table>",
        &[(0, 10, 10, 2, "blue")],
    ),
    (
        "column border",
        "<table><col class=b><col><tr><td></td><td></td></tr></table>",
        &[(0, 0, 14, 14, "blue"), (2, 2, 10, 10, "white")],
    ),
    (
        "colspan",
        "<table><tr><td class=b colspan=2></td></tr><tr><td class=b></td><td class=b></td></tr></table>",
        &[
            (0, 0, 26, 26, "blue"),
            (2, 2, 22, 10, "white"),
            (2, 14, 10, 10, "white"),
            (14, 14, 10, 10, "white"),
        ],
    ),
    (
        "rowspan",
        "<table><tr><td class=b rowspan=2></td><td class=b></td></tr><tr><td class=b></td></tr></table>",
        &[
            (0, 0, 26, 26, "blue"),
            (2, 2, 10, 22, "white"),
            (14, 2, 10, 10, "white"),
            (14, 14, 10, 10, "white"),
        ],
    ),
    (
        "table padding and spacing",
        "<table style='padding:9px;border-spacing:7px'><tr><td class=b></td></tr></table>",
        &[(0, 0, 14, 14, "blue"), (2, 2, 10, 10, "white")],
    ),
    (
        "table background",
        "<table style='background:gray'><tr><td class=b></td></tr></table>",
        &[(0, 0, 14, 14, "blue"), (2, 2, 10, 10, "gray")],
    ),
    (
        "odd width",
        "<table><tr><td style='border:3px solid blue'></td></tr></table>",
        &[(0, 0, 16, 16, "blue"), (3, 3, 10, 10, "white")],
    ),
    (
        "inherited",
        "<main style='border-collapse:collapse'><table style='border-collapse:inherit'><tr><td style='border:1px solid blue'></td></tr></table></main>",
        &[(0, 0, 12, 12, "blue"), (1, 1, 10, 10, "white")],
    ),
    (
        "rejected",
        "<table style='border-collapse:collapse;border-collapse:merge;border-collapse:separate collapse'><tr><td style='border:4px solid blue'></td></tr></table>",
        &[(0, 0, 18, 18, "blue"), (4, 4, 10, 10, "white")],
    ),
    (
        "separate",
        "<table style='border-collapse:initial'><tr><td style='border:1px solid blue'></td><td style='border:1px solid blue'></td></tr></table>",
        &[
            (0, 0, 24, 12, "blue"),
            (1, 1, 10, 10, "white"),
            (13, 1, 10, 10, "white"),
        ],
    ),
];

#[test]
fn authored_collapse() {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut failed = Vec::new();
    for (name, source, stripes) in CASES {
        assert!(names.insert(name) && sources.insert(source), "{name}");
        let html = format!("{COLLAPSE}{source}");
        for width in [160, 1024] {
            let actual = pixels(&render(&html, width as f64), width, 120);
            let expected = pixels(&render(&blocks(stripes), width as f64), width, 120);
            if actual != expected {
                failed.push(name);
                break;
            }
        }
    }
    println!("{} of {} matched", CASES.len() - failed.len(), CASES.len());
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn halves_belong_to_cells_and_links_follow_the_winner() {
    let scene = render(
        &format!(
            "{COLLAPSE}<table id=t><tr><a href=x class=b style='display:table-cell;width:10px;height:10px'></a>\
             <td style='border:2px solid lime' id=c></td></tr></table><p style='margin:0'>after</p>"
        ),
        320.,
    );
    for (x, y, link) in [
        (0., 0., Some(0)),
        (7., 7., Some(0)),
        // The first cell's border wins the shared line.
        (13.5, 7., Some(0)),
        (14., 7., None),
        (7., 14., None),
    ] {
        assert_eq!(scene.hit_test(x, y), link, "({x}, {y})");
    }
    assert_eq!(scene.anchors["c"], 1.);
    assert_eq!(scene.height, 34.);
}

#[test]
fn border_box_sizes_include_only_the_cell_halves() {
    equal(
        &format!(
            "{COLLAPSE}<table style='box-sizing:border-box;width:40px'>\
             <tr><td class=b style='box-sizing:border-box;height:20px'></td></tr></table>"
        ),
        &[(0, 0, 40, 22, "blue"), (2, 2, 36, 18, "white")],
    );
}

#[test]
fn a_caption_stays_above_the_shared_frame() {
    equal(
        &format!(
            "{COLLAPSE}<table><p style='display:table-caption;margin:0;height:9px;background:lime'></p>\
             <tr><td class=b></td></tr></table>"
        ),
        &[
            (0, 0, 14, 9, "lime"),
            (0, 9, 14, 14, "blue"),
            (2, 11, 10, 10, "white"),
        ],
    );
}

#[test]
fn missing_cells_leave_only_the_edges_of_real_boxes() {
    equal(
        &format!(
            "{COLLAPSE}<table><tr><td class=b></td><td class=b></td></tr><tr><td class=b></td></tr></table>"
        ),
        &[
            (0, 0, 26, 14, "blue"),
            (2, 2, 10, 10, "white"),
            (14, 2, 10, 10, "white"),
            (0, 14, 14, 12, "blue"),
            (2, 14, 10, 10, "white"),
        ],
    );
}

#[test]
fn a_grid_over_the_slot_budget_keeps_separate_borders() {
    // The first row defines the columns. Later rows hold one cell each, so
    // the lattice far exceeds the DOM. 256 × 256 slots is the last size
    // that fits the document budget.
    let page = |rows: usize| {
        let html = format!(
            "{COLLAPSE}<style>td{{width:0;height:1px;border:2px solid blue}}</style>\
             <table><tr>{}</tr>{}</table>",
            "<td></td>".repeat(256),
            "<tr><td></td></tr>".repeat(rows - 1)
        );
        render(&html, 320.).height
    };
    let shared = page(256);
    let separate = page(257);
    // Two borders per row become one, plus the outer halves.
    assert_eq!(shared, 256. * 3. + 2.);
    assert_eq!(separate, 257. * 5.);
    assert_eq!(page(256), shared);
    let recovered = format!(
        "{COLLAPSE}<style>.w{{height:1px;width:0}}</style><table><tr>{}</tr>{}</table>\
         <table><tr><td class=b></td><td class=b></td></tr></table>",
        "<td class=w></td>".repeat(256),
        "<tr><td class=w></td></tr>".repeat(256)
    );
    // A refused grid leaves the budget for the next table.
    assert_eq!(render(&recovered, 320.).height, 257. + 14.);
}
