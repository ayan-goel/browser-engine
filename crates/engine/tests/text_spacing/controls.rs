use super::{render, styled};
use engine::{
    css,
    html::{Document, NodeId, NodeKind, parse},
    image::Images,
    layout::{Case, Font, Run, Scene},
    paint::{PaintError, Painter, View},
};

fn cells(html: &str, width: f64) -> Scene {
    let html = format!("<body style='margin:0;font:20px/20px serif'>{html}");
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, width, &|s, _| 10. * s.chars().count() as f64)
}

fn find(doc: &Document, id: &str) -> NodeId {
    let mut stack = vec![doc.root()];
    while let Some(node) = stack.pop() {
        let data = doc.get(node).unwrap();
        if matches!(&data.kind, NodeKind::Element { attributes, .. } if attributes.get("id").is_some_and(|v| v == id))
        {
            return node;
        }
        stack.extend(&data.children);
    }
    panic!("missing {id}");
}

fn lines(scene: &Scene) -> Vec<(f64, f64, String, String)> {
    let run = |r: &Run| (r.x, r.width, r.text.clone(), r.rendered().into_owned());
    scene.runs.iter().map(run).collect()
}

#[test]
fn runs_keep_source_text_and_map_every_prefix() {
    let (scene, _) = render(
        "<a href=x style='white-space:nowrap;text-transform:uppercase;letter-spacing:2px;word-spacing:3px'>stra\u{df}e a</a>",
    );
    let run = &scene.runs[0];
    assert_eq!(
        (run.text.as_str(), &*run.rendered()),
        ("stra\u{df}e a", "STRASSE A")
    );
    let painter = Painter::new().unwrap();
    let measure = |s: &str, f: Font| painter.measure(s, f);
    // Find, selection and accessibility pass source offsets. The expanded
    // letter contributes both of its glyphs at one boundary.
    for (end, shown, added) in [
        (0, "", 0.),
        (4, "STRA", 8.),
        (6, "STRASS", 12.),
        (7, "STRASSE", 14.),
        (8, "STRASSE ", 19.),
        (9, "STRASSE A", 21.),
    ] {
        let expected = painter.measure(shown, run.font) + added;
        assert!((run.prefix(end, &measure) - expected).abs() < 1e-9, "{end}");
    }
    assert_eq!(run.prefix(run.text.len(), &measure), run.width);
    assert_eq!(scene.items.last().unwrap().bounds, run.bounds());
}

#[test]
fn underline_covers_added_space_and_controls_reset_inheritance() {
    let (_, pixels) =
        render("<span style='text-decoration:underline;letter-spacing:9px'>23</span>");
    let dark = |y: usize| (0..38).all(|x| pixels[4 * (y * 120 + x)] == 0);
    assert!((0..24).any(dark));
    let html = "<main style='letter-spacing:9px;word-spacing:9px;text-transform:uppercase;text-indent:9px'>\
        <input id=a value=ab><input id=b value=ab style='letter-spacing:inherit;text-transform:capitalize'>\
        <input id=c type=password value=ab style='letter-spacing:1px;letter-spacing:revert'></main>";
    let scene = cells(html, 2000.);
    let shown: Vec<_> = lines(&scene)
        .into_iter()
        .filter(|l| !l.2.trim().is_empty())
        .map(|l| (l.1, l.2, l.3))
        .collect();
    let expect = |w, a: &str, b: &str| (w, a.to_owned(), b.to_owned());
    assert_eq!(
        shown,
        [
            expect(20., "ab", "ab"),
            expect(38., "ab", "Ab"),
            expect(20., "••", "••")
        ]
    );
}

#[test]
fn capitalization_survives_emergency_cuts_and_hanging_spaces() {
    let html = "<div style='width:30px;text-transform:capitalize;overflow-wrap:anywhere;white-space:pre-wrap'>abcd  e<b>f</b>g\nh</div>";
    let shown: Vec<_> = lines(&cells(html, 200.)).into_iter().map(|l| l.3).collect();
    assert_eq!(shown, ["Abc", "d  ", "E", "f", "g", "H"]);
    // An expansion belongs to one source letter and cannot be divided.
    let html = "<div style='width:30px;text-transform:uppercase;overflow-wrap:anywhere'>a\u{df}\u{df}</div>";
    let shown: Vec<_> = lines(&cells(html, 200.))
        .into_iter()
        .map(|l| (l.2, l.3))
        .collect();
    assert_eq!(
        shown,
        [
            ("a\u{df}".into(), "ASS".into()),
            ("\u{df}".into(), "SS".into())
        ]
    );
}

#[test]
fn indentation_reaches_only_first_lines_and_clears_floats() {
    let xs = |html: &str, width| {
        lines(&cells(html, width))
            .into_iter()
            .map(|l| (l.0, l.2))
            .collect::<Vec<_>>()
    };
    let row = |x, s: &str| (x, s.to_owned());
    assert_eq!(
        xs(
            "<div style='text-indent:10px'><p style='margin:0'></p>a<span style='display:inline-block;width:40px'>b c d</span></div>",
            200.
        ),
        [row(0., "a"), row(20., "b c"), row(10., "d")]
    );
    assert_eq!(
        xs(
            "<pre style='margin:0;text-indent:10px'>\n\na\nb</pre>",
            200.
        ),
        [row(0., "a"), row(0., "b")]
    );
    // The indented word needs 40 px and must drop below the 30 px float.
    let scene = cells(
        "<div style='text-indent:20px'><i style='float:left;width:30px;height:20px'></i>ab</div>",
        60.,
    );
    assert_eq!((scene.runs[0].x, scene.runs[0].y), (20., 20.));
    let cell = "<div style='display:table;text-indent:50%'><span style='display:table-cell'>ab</span><span style='display:table-cell'>c</span></div>";
    assert_eq!(xs(cell, 200.), [row(10., "ab"), row(25., "c")]);
}

#[test]
fn negative_tracking_retains_an_empty_box_and_finite_work() {
    let scene = cells(
        "<div style='white-space:break-spaces;letter-spacing:-30px'>a   b\t\tc</div>",
        100.,
    );
    assert!(scene.runs.iter().all(|r| r.width >= 0. && r.x.is_finite()));
    // The box collapses at x = 115 while its last glyph lands near x = 37.
    // Without the retreat allowance the 60 px view would skip the run.
    let (scene, _) = render(
        "<div style='margin-left:115px;letter-spacing:-40px'>\u{2588}\u{2588}\u{2588}\u{2588}</div>",
    );
    assert_eq!(scene.runs[0].width, 0.);
    let view = View {
        width: 60,
        height: 24,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let pixels = Painter::new()
        .unwrap()
        .render(&scene, &Images::default(), view)
        .unwrap();
    assert!(
        pixels.chunks(4).any(|p| p[0] < 128),
        "retreating ink was culled"
    );
}

#[test]
fn expanded_text_spends_the_existing_run_limit() {
    let page = |n: usize, value: &str| {
        let html = format!(
            "<div style='white-space:nowrap;{value}'>{}</div>",
            "\u{df}".repeat(n)
        );
        let doc = parse([html.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| None);
        let mut painter = Painter::new().unwrap();
        let scene = styled::layout(&doc, &styles, 120., &|s, f| painter.measure(s, f));
        let view = View {
            width: 120,
            height: 24,
            scale: 1.,
            scroll: 0.,
            focus: None,
        };
        painter.render(&scene, &Images::default(), view).map(drop)
    };
    assert_eq!(page(4096, "letter-spacing:1px"), Ok(()));
    assert_eq!(page(2048, "text-transform:uppercase"), Ok(()));
    assert_eq!(
        page(2049, "text-transform:uppercase"),
        Err(PaintError::InvalidGeometry)
    );
    assert_eq!(
        page(2, "letter-spacing:1e308px;word-spacing:-1e308px"),
        Err(PaintError::InvalidGeometry)
    );
}

#[test]
fn computed_values_resolve_once_and_stay_absent_on_ordinary_styles() {
    let html = "<main id=a style='font-size:10px;letter-spacing:.2em;word-spacing:1rem;text-transform:capitalize;text-indent:25%'>\
        <p id=b style='font-size:40px'></p><p id=c style='letter-spacing:NORMAL;word-spacing:initial;text-transform:none;text-indent:0'></p></main>";
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let read = |id| {
        let node = find(&doc, id);
        let s = &styles[&node];
        (
            s.letter_spacing(),
            s.word_spacing(),
            s.text_transform(),
            s.text_indent(),
        )
    };
    let parent = (2., 16., Case::Capitalize, css::Length::Percent(25.));
    assert_eq!((read("a"), read("b")), (parent, parent));
    assert_eq!(read("c"), (0., 0., Case::None, css::Length::Px(0.)));
}
