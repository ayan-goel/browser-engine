//! One observation compares a limited fragment with explicit geometry.
use engine::{css, html::parse, layout::Scene, styled};
use std::collections::HashSet;

#[path = "box_limits/cases.rs"]
mod cases;
#[path = "box_limits/contexts.rs"]
mod contexts;
#[path = "box_limits/controls.rs"]
mod controls;

fn render(fragment: &str, width: f64) -> Scene {
    // Visible backgrounds expose the used box, not just the text inside it.
    let html = format!(
        "<style>body{{margin:0;line-height:20px}}div,b,span,t{{background:#eee}}\
         b{{font-weight:normal}}t{{display:table}}c{{display:table-cell}}</style>\
         <body>{fragment}<p style='margin:0'>Z</p>"
    );
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let picture = styled::Picture {
        index: 0,
        width: 100,
        height: 50,
    };
    styled::with_images(
        &doc,
        &styles,
        width,
        &|s, _| 10. * s.chars().count() as f64,
        &|_| Some(picture),
    )
}

#[test]
fn authored_box_limits() {
    let mut names = HashSet::new();
    let mut failed = Vec::new();
    for (name, source, control) in (cases::BLOCKS.into_iter())
        .chain(cases::HEIGHTS)
        .chain(cases::SHRINK_TO_FIT)
        .chain(cases::IMAGES)
        .chain(contexts::FLEX)
        .chain(contexts::GRID)
        .chain(contexts::TABLES)
        .chain(contexts::CASCADE)
    {
        assert!(names.insert(name) && source != control);
        if render(source, 300.) != render(control, 300.) {
            failed.push(name);
        }
    }
    assert_eq!(names.len(), 72);
    println!(
        "Local box limits selected=72 passed={} failed={} skipped=0",
        72 - failed.len(),
        failed.len()
    );
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn responsive_limits_match_fixed_controls_across_formatters() {
    for (source, control) in [
        (
            "<div style='max-width:min(100% - 20px,240px);margin:0 auto'>A</div>",
            "<div style='width:240px;margin:0 auto'>A</div>",
        ),
        (
            "<div style='width:20px;min-width:max(25%,100px);max-width:60px'>A</div>",
            "<div style='width:100px'>A</div>",
        ),
        (
            "<div style='height:100px'><div style='min-block-size:clamp(30px,60%,90px)'>A</div></div>",
            "<div style='height:100px'><div style='height:60px'>A</div></div>",
        ),
        (
            "<div style='height:120px'><div style='height:100px;max-height:min(50%,80px)'>A</div></div>",
            "<div style='height:120px'><div style='height:60px'>A</div></div>",
        ),
        (
            "<div style='box-sizing:border-box;max-inline-size:min(60%,200px);padding:0 10px'>A</div>",
            "<div style='width:160px;padding:0 10px'>A</div>",
        ),
        (
            "<div style='display:flex'><div style='width:200px;max-width:min(50%,180px)'>A</div><div>B</div></div>",
            "<div style='display:flex'><div style='width:150px'>A</div><div>B</div></div>",
        ),
        (
            "<div style='display:grid;grid-template-columns:160px'><div style='max-width:clamp(40px,50%,120px)'>A</div></div>",
            "<div style='display:grid;grid-template-columns:160px'><div style='width:80px'>A</div></div>",
        ),
        (
            "<img src=x style='display:block;max-width:min(20%,90px)'>",
            "<img src=x style='display:block;width:60px;height:30px'>",
        ),
    ] {
        assert!(render(source, 300.) == render(control, 300.), "{source}");
    }
}
