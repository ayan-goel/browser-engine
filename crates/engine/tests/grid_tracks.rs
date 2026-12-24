//! One observation compares a grid with explicit tracks or alignment to a
//! block document whose sizes and margins spell out the derived rectangles.
use engine::{css, html::parse, image::Images, layout::Scene, paint, styled};
use std::collections::HashSet;

#[path = "grid_tracks/align.rs"]
mod align;
#[path = "grid_tracks/controls.rs"]
mod controls;
#[path = "grid_tracks/place.rs"]
mod place;
#[path = "grid_tracks/repeat.rs"]
mod repeat;
#[path = "grid_tracks/rows.rs"]
mod rows;
#[path = "grid_tracks/sizes.rs"]
mod sizes;
#[path = "grid_tracks/spans.rs"]
mod spans;

/// Border box in CSS pixels relative to the container's content origin.
type Rect = [f64; 4];

struct Case {
    name: &'static str,
    container: &'static str,
    size: [f64; 2],
    // Style, text and expected rectangle in source order.
    items: &'static [(&'static str, &'static str, Rect)],
}

const COUNT: usize = 107;

fn render(body: &str) -> Scene {
    let html = format!(
        "<style>body{{margin:0;line-height:10px}}main{{background:silver}}\
         a:first-child{{background:red}}a:nth-child(2){{background:lime}}\
         a:nth-child(3){{background:blue}}a:nth-child(4){{background:teal}}</style>{body}"
    );
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 320., &|s, _| 10. * s.chars().count() as f64)
}

fn fragment(case: &Case, explicit: bool) -> String {
    let [width, height] = case.size;
    let mut html = if explicit {
        format!("<main style='display:flow-root;width:{width}px;height:{height}px'>")
    } else {
        format!(
            "<main style='display:grid;width:{width}px;{}'>",
            case.container
        )
    };
    let mut bottom = 0.;
    for (index, (style, text, [x, y, w, h])) in case.items.iter().enumerate() {
        html += &format!("<a id=n{index} href=l{index} style='{style}");
        if explicit {
            // Block flow resumes at the previous bottom edge. A signed top
            // margin reaches every rectangle without any grid behavior.
            let top = y - bottom;
            bottom = y + h;
            html += &format!(
                ";display:block;box-sizing:border-box;width:{w}px;height:{h}px;\
                 min-width:0;max-width:none;min-height:0;max-height:none;\
                 margin:{top}px 0 0 {x}px"
            );
        }
        html += &format!("'>{text}</a>");
    }
    html + "</main>"
}

fn pixels(scene: &Scene) -> Vec<u8> {
    let view = paint::View {
        width: 160,
        height: 120,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let mut painter = paint::Painter::new().unwrap();
    painter.render(scene, &Images::default(), view).unwrap()
}

#[test]
fn authored_grid_tracks_matrix() {
    let mut names = HashSet::new();
    let mut sources = HashSet::new();
    let mut count = 0;
    let mut failed = 0;
    for case in [
        sizes::CASES,
        spans::CASES,
        repeat::CASES,
        place::CASES,
        rows::CASES,
        align::CASES,
    ]
    .into_iter()
    .flatten()
    {
        let source = fragment(case, false);
        assert!(names.insert(case.name) && sources.insert(source.clone()));
        let scene = render(&source);
        let expected = render(&fragment(case, true));
        // Whole scenes cover paint order, text order, anchors, links and
        // height. Pixels and hits then exercise both consumers.
        let mut equal = scene == expected && pixels(&scene) == pixels(&expected);
        for (x, y) in (0..160).flat_map(|x| (0..120).map(move |y| (x as f64, y as f64))) {
            equal &= scene.hit_test(x, y) == expected.hit_test(x, y);
        }
        count += 1;
        if !equal {
            failed += 1;
            eprintln!("{}: expected {expected:#?}, got {scene:#?}", case.name);
        }
    }
    eprintln!(
        "authored grid tracks: {}/{count} passed, {failed} failed, 0 skipped",
        count - failed
    );
    assert_eq!((count, failed), (COUNT, 0));
}
