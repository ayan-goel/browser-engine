//! Each original input counts once, including the descendant and recovery checks.
use engine::{
    css::{
        self, Computed, Length,
        LineHeight::{self, *},
    },
    html::{self, NodeKind},
    layout::Font,
};
use std::collections::HashSet;

// Size, bold, italic, mono, computed height, used height, child's used height.
type Metrics = (f64, bool, bool, bool, LineHeight, f64, f64);
const PRIOR: Metrics = (13., true, true, true, Px(31.), 31., 31.);
const PARENT: Metrics = (20., false, true, false, Factor(2.), 40., 20.);
const INITIAL: Metrics = (16., false, false, false, Normal, 18., 11.);
const SERIF: Metrics = (20., false, false, false, Normal, 23., 11.);
const EMPHASIS: Metrics = (20., true, true, false, Factor(1.5), 30., 15.);

const VALID: [(&str, Metrics); 24] = [
    ("20px serif", SERIF),
    ("normal 20px Georgia", SERIF),
    ("normal normal 20px/normal serif", SERIF),
    ("italic 700 20px/1.5 serif", EMPHASIS),
    ("700 italic 20px / 1.5 Georgia", EMPHASIS),
    ("ITALIC BOLD 1em /1.5 SERIF", EMPHASIS),
    (
        "bold italic 125%/ 120% Menlo",
        (25., true, true, true, Px(30.), 30., 30.),
    ),
    (
        "normal italic 1rem/2em monospace",
        (16., false, true, true, Px(32.), 32., 32.),
    ),
    (
        "italic normal 10px/2rem serif",
        (10., false, true, false, Px(32.), 32., 32.),
    ),
    (
        "normal 600 20px monospace",
        (20., true, false, true, Normal, 23., 11.),
    ),
    (
        "bold normal 20px serif",
        (20., true, false, false, Normal, 23., 11.),
    ),
    ("599.5 20px serif", SERIF),
    ("1 20px serif", SERIF),
    (
        "1000 0/0 serif",
        (0., true, false, false, Factor(0.), 0., 0.),
    ),
    ("0 monospace", (0., false, false, true, Normal, 0., 11.)),
    (
        "20px 'Page, Book', Missing Face, 'MENLO', serif",
        (20., false, false, true, Normal, 23., 11.),
    ),
    ("20px Georgia, monospace", SERIF),
    (
        "20px/calc(1em + 5px) serif",
        (20., false, false, false, Px(25.), 25., 25.),
    ),
    (
        "20px/calc(3 * .5) serif",
        (20., false, false, false, Factor(1.5), 30., 15.),
    ),
    ("initial", INITIAL),
    ("INHERIT", PARENT),
    ("unset", PARENT),
    ("revert", PARENT),
    ("revert-layer", PARENT),
];

const INVALID: [&str; 24] = [
    "caption",
    "bold serif",
    "italic 700",
    "20px",
    "20px/1.5",
    "-1px serif",
    "12zz serif",
    "20 serif",
    "1001 20px serif",
    "bold 500 20px serif",
    "italic italic 20px serif",
    "normal bold italic 20px serif",
    "small-caps 20px serif",
    "oblique 20px serif",
    "20px 1.5 serif",
    "20px/ serif",
    "20px/-1 serif",
    "20px/1/2 serif",
    "20px/calc(1 + 1px) serif",
    "20px Unknown,, serif",
    "20px serif,",
    "20px serif,,Menlo",
    "20px serif, inherit",
    "20px serif, url(face)",
];

fn by_id(source: &str, target: &str) -> Computed {
    let doc = html::parse([source.as_bytes()], None).unwrap();
    css::compute(&doc, &|_| panic!("unexpected resource"))
        .into_iter()
        .find_map(|(id, style)| {
            let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
                return None;
            };
            (attributes.get("id")? == target).then_some(style)
        })
        .unwrap()
}

fn observe(value: &str) -> (Metrics, bool) {
    let source = format!(
        "<style>body{{font-size:20px;font-style:italic;line-height:2}}\
        #x{{font-size:13px;font-weight:bold;font-style:italic;font-family:Menlo;line-height:31px;\
        font:{value}!important;width:37px}}</style>\
        <div id=x><span id=y style='font-size:10px'>Chapter</span></div>"
    );
    let x = by_id(&source, "x");
    let y = by_id(&source, "y");
    let Font {
        size,
        bold,
        italic,
        face,
    } = x.font;
    let mono = face == engine::layout::Typeface::Mono;
    let height = x.computed_line_height();
    let inherited = y.font
        == Font {
            size: 10.,
            ..x.font
        }
        && y.computed_line_height() == height;
    (
        (
            size,
            bold,
            italic,
            mono,
            height,
            x.line_height,
            y.line_height,
        ),
        inherited && x.width() == Length::Px(37.),
    )
}

#[test]
fn authored_font_matrix() {
    let mut seen = HashSet::new();
    let mut failed = 0;
    for (value, expected) in VALID.into_iter().chain(INVALID.map(|v| (v, PRIOR))) {
        assert!(seen.insert(value));
        let (actual, recovered) = observe(value);
        if actual != expected || !recovered {
            failed += 1;
            eprintln!("{value}: {actual:?}, expected {expected:?}, recovered={recovered}");
        }
    }
    println!(
        "Local font shorthand selected=48 passed={} failed={failed} skipped=0",
        seen.len() - failed
    );
    assert_eq!((seen.len(), failed), (48, 0));
}

#[path = "font_shorthand/controls.rs"]
mod controls;
