use super::*;

// Fixed advances isolate geometry from font fallback and machine-specific metrics.
fn measure(text: &str, _: Font) -> f64 {
    text.chars().count() as f64 * 10.
}

#[test]
fn spaces_collapse_across_inline_boundaries_and_not_around_lines() {
    let mut flow = Flow::new(800., &measure);
    let style = Style::default();
    flow.text("  A\t", style);
    flow.text("  small\u{a0}step  ", style);
    flow.break_line(style.font);
    flow.text("   B", style);
    let scene = flow.finish();
    assert_eq!(scene.runs[0].text, "A small\u{a0}step");
    assert_eq!(scene.runs[1].text, "B");
    assert_eq!(scene.runs[0].x, scene.runs[1].x);
}

#[test]
fn wrapped_link_only_activates_inside_its_fragments() {
    let mut flow = Flow::new(160., &measure);
    let style = Style {
        link: Some(0),
        ..Style::default()
    };
    flow.text("apples pears limes", style);
    let scene = flow.finish();
    assert!(scene.runs.len() >= 2);
    for run in &scene.runs {
        assert_eq!(scene.hit_test(run.x, run.y), Some(0));
        assert_eq!(scene.hit_test(run.x + run.width, run.y), None);
        assert_eq!(scene.hit_test(run.x, run.y + run.height), None);
        assert!(!run.text.starts_with(' '));
    }
}

#[test]
fn space_before_a_link_belongs_to_plain_text() {
    let mut flow = Flow::new(800., &measure);
    flow.text("Go ", Style::default());
    flow.text(
        "next",
        Style {
            link: Some(0),
            ..Style::default()
        },
    );
    let scene = flow.finish();
    let link = scene.runs.last().unwrap();
    assert_eq!(link.text, "next");
    assert_eq!(scene.hit_test(link.x - 1., link.y), None);
    assert_eq!(link.x, scene.runs[0].x + 30.);
}

#[test]
fn preformatted_text_retains_blank_lines_and_spacing() {
    let mut flow = Flow::new(800., &measure);
    let style = Style {
        pre: true,
        ..Style::default()
    };
    flow.text(" a  b  \n\nc\nlast", style);
    let scene = flow.finish();
    let runs = scene.runs;
    assert_eq!(runs[0].text, " a  b  ");
    assert_eq!(runs[1].y - runs[0].y, 2. * (runs[2].y - runs[1].y));
}

#[test]
fn advances_and_wraps_use_the_same_string_as_native_drawing() {
    let measure = |text: &str, _: Font| (text.len() * 10) as f64 + 0.5;
    let mut flow = Flow::new(800., &measure);
    flow.text("the same run", Style::default());
    let scene = flow.finish();
    let run = &scene.runs[0];
    assert_eq!(run.width, measure(&run.text, run.font));
}

#[test]
fn paint_order_and_clipping_decide_which_link_is_visible() {
    let mut flow = Flow::new(320., &measure);
    flow.text(
        "a link",
        Style {
            link: Some(0),
            ..Style::default()
        },
    );
    let mut scene = flow.finish();
    let bounds = scene.runs[0].bounds();
    let clip = Rect {
        width: 15.,
        ..bounds
    };
    scene.items.push(Item {
        bounds,
        clip: Some(clip),
        link: None,
        paint: Paint::Fill { color: 0x112233ff },
    });
    let (x, y) = (bounds.x, bounds.y);
    assert_eq!(scene.hit_test(x, y), None);
    assert_eq!(scene.hit_test(x + 15., y), Some(0));
    scene.items[0].clip = Some(Rect {
        width: 20.,
        ..bounds
    });
    assert_eq!(scene.hit_test(x + 20., y), None);
    assert_eq!(
        clip.intersect(Rect {
            x: x + 15.,
            ..bounds
        })
        .width,
        0.
    );
}
