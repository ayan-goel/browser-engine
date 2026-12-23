#[path = "white_space_cases.rs"]
mod white_space_cases;

use engine::css::{Length, WhiteSpace};

#[test]
fn pinned_white_space() {
    let cases = white_space_cases::cases();
    let mut passed = 0;
    let mut failures = 0;
    let mut known = 0;
    let mut improvements = 0;
    for case in &cases {
        let prior = [
            "normal",
            "pre",
            "nowrap",
            "pre-line",
            "pre-wrap",
            "preserve nowrap discard-before discard-after discard-inner",
        ];
        // Each reference must override every prior state. A dropped declaration
        // can agree with one of them, even when the input is a shorthand.
        let actual = prior.map(|value| {
            let page = format!(
                r#"<div id="target" style="white-space:{value};white-space:{};width:73px"></div>"#,
                case.input
            );
            let style = super::target_style(&page);
            assert_eq!(style.width(), Length::Px(73.), "{case:?}");
            canonical(style)
        });
        let expected = case.reference.map_or(prior, |keyword| [keyword; 6]);
        let id = format!("{}:{} white-space:{}", case.file, case.line, case.input);
        match (case.known_gap(), &actual) {
            (true, state) if state == &prior => {
                known += 1;
                println!(
                    "{id} known failure: expected {}, retained all six controls",
                    expected[0]
                );
            }
            (true, state) if state == &expected => {
                improvements += 1;
                println!("{id} unexpected pass: got {actual:?}");
            }
            (false, state) if state == &expected => passed += 1,
            _ => {
                failures += 1;
                println!("{id} expected {expected:?}, got {actual:?}");
            }
        }
    }
    println!(
        "CSS white-space vectors: selected={}, passed={passed}, known failures={known}, \
         unexpected failures={failures}, unexpected passes={improvements}, skipped=0",
        cases.len()
    );
    assert_eq!((failures, improvements), (0, 0));
    assert_eq!((passed, known), (65, 7));
}

// Compare the actual components to the pinned spelling. An explicit trim
// group precludes legacy aliases and omits the initial collapse and wrap.
fn canonical(style: engine::css::Computed) -> String {
    use WhiteSpace::*;
    let mut parts: Vec<_> = match (
        style.white_space(),
        style.white_space_trim() == Default::default(),
    ) {
        (Normal, true) => vec!["normal"],
        (Pre, true) => vec!["pre"],
        (PreLine, true) => vec!["pre-line"],
        (PreWrap, true) => vec!["pre-wrap"],
        (NoWrap, _) => vec!["nowrap"],
        (Normal, false) => vec![],
        (Pre, false) => vec!["preserve", "nowrap"],
        (PreLine, false) => vec!["preserve-breaks"],
        (PreWrap, false) => vec!["preserve"],
    };
    parts.extend(style.white_space_trim().keywords());
    parts.join(" ")
}

#[test]
fn trim_spellings_match_explicitly_cut_text_and_link_pixels() {
    use engine::{
        css, html,
        image::Images,
        paint::{Painter, View},
        styled,
    };
    let mut painter = Painter::new().unwrap();
    let mut checked = 0;
    for case in white_space_cases::cases() {
        let Some(reference) = case.reference.filter(|v| v.contains("discard-")) else {
            continue;
        };
        checked += 1;
        let mode = match reference.split_once("discard-").unwrap().0 {
            "" => "normal",
            "preserve " => "pre-wrap",
            "preserve nowrap " => "pre",
            "nowrap " => "nowrap",
            other => panic!("unreviewed mode {other}"),
        };
        // Separate rows expose each side. Adjacent inner and outer spaces
        // could otherwise collapse to one separator even with a missing cut.
        let markup = |value: &str, before: &str, after: &str, inner: &str| {
            format!(
                "<style>body{{margin:0;line-height:20px}}a{{white-space:{value};background:blue;color:white}}</style>\
             <div>A{before}<a href=x>B C</a>{after}D</div>\
             <div>A<a href=y>{inner}<b>B</b>\tC\nD{inner}</a>E</div>"
            )
        };
        let gap = " \t\n ";
        let input = markup(case.input, gap, gap, gap);
        let keep = |flag: &str| if reference.contains(flag) { "" } else { gap };
        let control = markup(
            mode,
            keep("discard-before"),
            keep("discard-after"),
            keep("discard-inner"),
        );
        for width in [40, 320] {
            let mut draw = |source: &str| {
                let document = html::parse([source.as_bytes()], None).unwrap();
                let styles = css::compute(&document, &|_| None);
                let scene = styled::layout(&document, &styles, width as f64, &|s, f| {
                    painter.measure(s, f)
                });
                let view = View {
                    width,
                    height: 240,
                    scale: 1.,
                    scroll: 0.,
                    focus: None,
                };
                let pixels = painter.render(&scene, &Images::default(), view).unwrap();
                (scene, pixels)
            };
            let actual = draw(&input);
            let expected = draw(&control);
            assert_eq!(actual.0.links, ["x", "y"]);
            assert_eq!(actual.0, expected.0, "{case:?} at {width}");
            assert!(actual.1 == expected.1, "{case:?} at {width}");
        }
    }
    assert_eq!(checked, 22);
}
