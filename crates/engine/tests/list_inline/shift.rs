//! Inline placement against coordinates worked out from the pinned serif
//! face: ascent 1825, descent 443 and x-height 940 of 2048 units.
use super::*;

/// Distance of the baseline below the center of a line, in em.
const DROP: f64 = (1825. - 443.) / 2048. / 2.;
const ASCENT: f64 = 1825. / 2048.;
const DESCENT: f64 = 443. / 2048.;

/// Name, page, runs as text, x and center below the line's own center, then
/// the space that the moved boxes add above and below a 20 px line.
type Moved = (
    &'static str,
    &'static str,
    &'static [(&'static str, f64, f64, f64)],
    f64,
    f64,
);

// `sub` and `sup` have a 13⅓ px font in a 16 px line of their own.
const SMALL: f64 = 40. / 3.;
const RISE: f64 = DROP * (16. - SMALL) - 16. / 3.;
const FALL: f64 = DROP * (16. - SMALL) + 16. / 5.;

const CASES: [Moved; 18] = [
    (
        "superscript",
        "A<sup>1</sup>B",
        &[
            ("A", 0., 20., 0.),
            ("1", 10., 16., RISE),
            ("B", 20., 20., 0.),
        ],
        8. - RISE - 10.,
        0.,
    ),
    (
        "subscript",
        "A<sub>1</sub>B",
        &[
            ("A", 0., 20., 0.),
            ("1", 10., 16., FALL),
            ("B", 20., 20., 0.),
        ],
        0.,
        8. + FALL - 10.,
    ),
    (
        "both share a line",
        "<sub>1</sub><sup>2</sup>",
        &[("1", 0., 16., FALL), ("2", 10., 16., RISE)],
        8. - RISE - 10.,
        8. + FALL - 10.,
    ),
    (
        "a tall line has room",
        "<span style='line-height:32px'>A<sup>1</sup></span>",
        // The strut grows to 32 px, six above and six below.
        &[("A", 0., 32., 0.), ("1", 10., 16., RISE)],
        6.,
        6.,
    ),
    (
        "baseline undoes it",
        "A<sup style='vertical-align:baseline'>1</sup>",
        &[("A", 0., 20., 0.), ("1", 10., 16., DROP * (16. - SMALL))],
        0.,
        0.,
    ),
    (
        "length",
        "A<span style='vertical-align:4px'>B</span>",
        &[("A", 0., 20., 0.), ("B", 10., 20., -4.)],
        4.,
        0.,
    ),
    (
        "negative em",
        "A<span style='vertical-align:-.5em'>B</span>",
        &[("A", 0., 20., 0.), ("B", 10., 20., 8.)],
        0.,
        8.,
    ),
    (
        "percentage of its own line height",
        "A<span style='vertical-align:50%;line-height:10px'>B</span>",
        &[("A", 0., 20., 0.), ("B", 10., 10., -5.)],
        0.,
        0.,
    ),
    (
        "middle",
        "A<span style='vertical-align:middle;line-height:10px'>B</span>",
        &[
            ("A", 0., 20., 0.),
            ("B", 10., 10., 16. * (DROP - 940. / 4096.)),
        ],
        0.,
        0.,
    ),
    (
        "text top",
        "A<span style='vertical-align:text-top;line-height:10px'>B</span>",
        &[
            ("A", 0., 20., 0.),
            ("B", 10., 10., 16. * (DROP - ASCENT) + 5.),
        ],
        0.,
        0.,
    ),
    (
        "text bottom",
        "A<span style='vertical-align:text-bottom;line-height:10px'>B</span>",
        &[
            ("A", 0., 20., 0.),
            ("B", 10., 10., 16. * (DROP + DESCENT) - 5.),
        ],
        0.,
        0.,
    ),
    (
        "keywords in full size",
        "A<span style='vertical-align:super'>B</span><span style='vertical-align:sub'>C</span>",
        &[
            ("A", 0., 20., 0.),
            ("B", 10., 20., -16. / 3.),
            ("C", 20., 20., 16. / 5.),
        ],
        16. / 3.,
        16. / 5.,
    ),
    (
        "nested distances add up",
        "<span style='vertical-align:4px'>A<b style='vertical-align:4px'>B</b><i>C</i></span>",
        &[
            ("A", 0., 20., -4.),
            ("B", 10., 20., -8.),
            ("C", 20., 20., -4.),
        ],
        8.,
        0.,
    ),
    (
        "a block inside starts afresh",
        "<span style='vertical-align:4px'><span style='display:inline-block'>A</span></span>",
        &[("A", 0., 20., 0.)],
        0.,
        0.,
    ),
    (
        "explicit inherit",
        "<span style='vertical-align:3px'>A<b style='vertical-align:inherit'>B</b></span>",
        &[("A", 0., 20., -3.), ("B", 10., 20., -6.)],
        6.,
        0.,
    ),
    (
        "a keyword replaces a length",
        "<span style='vertical-align:9px;vertical-align:initial'>A</span>",
        &[("A", 0., 20., 0.)],
        0.,
        0.,
    ),
    (
        "rejected values keep the last one",
        "<span style='vertical-align:4px;vertical-align:4;vertical-align:super 1px;vertical-align:text-middle'>A</span>",
        &[("A", 0., 20., -4.)],
        4.,
        0.,
    ),
    (
        "only the line that holds it grows",
        "A<br><span style='vertical-align:4px'>B</span>",
        // The second line starts 20 px down, so its center does too.
        &[("A", 0., 20., -4.), ("B", 0., 20., 16.)],
        4.,
        20.,
    ),
];

#[test]
fn authored_inline_placement() {
    let mut names = HashSet::new();
    let mut failed = Vec::new();
    for (name, source, runs, above, below) in CASES {
        assert!(names.insert(name), "{name}");
        let scene = render(&format!("{STANDARD}{BASE}{source}"), 320.);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let center = above + 10.;
        let matches = near(scene.height, above + 20. + below)
            && scene.runs.len() == runs.len()
            && scene
                .runs
                .iter()
                .zip(runs)
                .all(|(run, &(text, x, height, at))| {
                    run.text == text
                        && near(run.x, x)
                        && near(run.height, height)
                        && near(run.y, center + at - height / 2.)
                });
        if !matches {
            let actual: Vec<_> = scene
                .runs
                .iter()
                .map(|r| (&r.text, r.x, r.height, r.y + r.height / 2. - center))
                .collect();
            failed.push(format!("{name}: {actual:?} height {}", scene.height));
        }
    }
    println!("{} of {} matched", CASES.len() - failed.len(), CASES.len());
    assert!(failed.is_empty(), "{failed:#?}");
}
