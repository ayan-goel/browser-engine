//! Original horizontal LTR controls. Each row observes both physical edge sets.
use engine::{
    css::{self, Edges, Length, Length::*},
    html::{self, NodeKind},
};
use std::collections::HashSet;

// All expected arrays use top, right, bottom, left order in CSS pixels.
type Pixels = [i16; 4];
const M: Pixels = [1, 2, 3, 4];
const P: Pixels = [5, 6, 7, 8];

const INLINE: [(&str, Pixels, Pixels); 24] = [
    ("margin-inline:9px", [1, 9, 3, 9], P),
    ("margin-block:9px", [9, 2, 9, 4], P),
    ("padding-inline:9px", M, [5, 9, 7, 9]),
    ("padding-block:9px", M, [9, 6, 9, 8]),
    ("margin-inline:-2px 0", [1, 0, 3, -2], P),
    ("margin-block:1em -1rem", [12, 2, -16, 4], P),
    ("padding-inline:1rem .5em", M, [5, 6, 7, 16]),
    ("padding-block:0 /**/ 2em", M, [0, 6, 24, 8]),
    ("margin-inline-start:-9px", [1, 2, 3, -9], P),
    ("margin-inline-end:10px", [1, 10, 3, 4], P),
    ("margin-block-start:11px", [11, 2, 3, 4], P),
    ("margin-block-end:12px", [1, 2, 12, 4], P),
    ("padding-inline-start:13px", M, [5, 6, 7, 13]),
    ("PADDING-Inline-END:14px", M, [5, 14, 7, 8]),
    ("padding-block-start:15px", M, [15, 6, 7, 8]),
    ("padding-block-end:16px", M, [5, 6, 16, 8]),
    ("margin-inline:inherit", [1, 40, 3, 80], P),
    ("padding-block:INHERIT", M, [11, 6, 33, 8]),
    ("margin-block-start:initial", [0, 2, 3, 4], P),
    ("padding-inline:unset", M, [5, 0, 7, 0]),
    ("margin-block:revert", [12, 2, 12, 4], P),
    ("padding-inline:revert-layer", M, [5, 0, 7, 40]),
    ("margin:revert;margin-inline-end:9px", [12, 9, 12, 0], P),
    (
        "padding-left:revert-layer;padding-block:0",
        M,
        [0, 6, 0, 40],
    ),
];

const CASCADE: [(&str, &str, Pixels, Pixels); 8] = [
    (
        "#x{margin-inline:9px 10px}.list{margin:0}",
        "",
        [0, 10, 0, 9],
        P,
    ),
    (
        "#x{padding-top:9px}.list{padding-block:10px 11px}",
        "",
        M,
        [9, 6, 11, 8],
    ),
    (
        "ul{margin-block:9px}ul{margin-bottom:11px}",
        "",
        [9, 2, 11, 4],
        P,
    ),
    (
        "ul{padding-inline-end:22px;padding-inline:9px;padding-left:3px}",
        "",
        M,
        [5, 9, 7, 3],
    ),
    (
        "ul{margin-inline-start:9px!important}",
        "margin:0",
        [0, 0, 0, 9],
        P,
    ),
    (
        "#x{padding-right:12px!important}",
        "padding-inline:1px 2px",
        M,
        [5, 12, 7, 1],
    ),
    (
        "#x{margin:0!important}",
        "margin-block:inherit!important",
        [20, 0, 60, 0],
        P,
    ),
    (
        "ul{padding-block:9px!important}",
        "padding:2px 4px!important;padding-inline-end:0!important",
        M,
        [2, 0, 2, 4],
    ),
];

const INVALID: [&str; 16] = [
    "margin-inline:",
    "padding-block:1px 2px 3px",
    "margin-block:1px 2px 3px 4px",
    "margin-inline:9px,10px",
    "padding-inline:9px/**/10px",
    "padding-inline:9px -2px",
    "padding-block:auto 10px",
    "padding-inline-end:auto",
    "margin-inline:9px inherit",
    "margin-block:unset 9px",
    "padding-block:initial initial",
    "padding-inline:9px revert",
    "margin-block-start:10px 20px",
    "padding-block-end:2",
    "margin-inline:auto calc(2px + 1)",
    "padding-block:10px calc(2px * 3px)",
];

fn subject(sheet: &str, inline: &str) -> css::Computed {
    let page = format!(
        "<style>main{{font-size:20px;margin:1em 2em 3em 4em;padding:11px 22px 33px 44px}}\
        ul{{font-size:12px;margin:1px 2px 3px 4px;padding:5px 6px 7px 8px}}{sheet}</style>\
        <main><ul class=list id=x style='{inline};width:73px'></ul></main>"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    css::compute(&doc, &|_| panic!("unexpected sheet"))
        .into_iter()
        .find(|(id, _)| {
            matches!(&doc.get(*id).unwrap().kind, NodeKind::Element { name, .. } if name == "ul")
        })
        .unwrap()
        .1
}

#[test]
fn logical_edges_matrix() {
    let px = |values: Pixels| Edges::from(values.map(|v| Px(f64::from(v))));
    let mut seen = HashSet::new();
    let mut failures = Vec::new();
    let mut check = |sheet: &str, inline: &str, margin, padding| {
        let source = (sheet.to_owned(), inline.to_owned());
        assert!(seen.insert(source.clone()), "duplicate {source:?}");
        let style = subject(sheet, inline);
        let got = (style.margin(), style.padding(), style.width());
        let expected = (px(margin), px(padding), Px(73.));
        if got != expected {
            failures.push((source, expected, got));
        }
    };
    for (inline, margin, padding) in INLINE {
        check("", inline, margin, padding);
    }
    for (sheet, inline, margin, padding) in CASCADE {
        check(sheet, inline, margin, padding);
    }
    for invalid in INVALID {
        check("", &format!("{invalid}!important"), M, P);
    }
    assert_eq!(seen.len(), 48);
    println!(
        "Local logical edges selected=48 passed={} failed={} skipped=0",
        48 - failures.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn typed_edges_keep_auto_percentage_and_calculated_ranges_distinct() {
    let style = subject(
        "",
        "margin-block:auto 12%;margin-inline:calc(25% - 1em) auto;\
        padding-inline:0% calc(1rem - 10%);padding-block:calc(-2px)",
    );
    let calc = |px, percent, nonnegative| Length::Calc {
        px,
        percent,
        nonnegative,
    };
    assert_eq!(
        style.margin(),
        Edges::from([Auto, Auto, Percent(12.), calc(-12., 25., false)])
    );
    assert_eq!(
        style.padding(),
        Edges::from([Px(0.), calc(16., -10., true), Px(0.), Percent(0.)])
    );
}

#[path = "logical_edges/replay.rs"]
mod replay;
