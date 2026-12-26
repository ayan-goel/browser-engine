//! Boxes that must not overlap floats, and clearing one side. One observation
//! is a page whose words must land on coordinates that follow from CSS 2.2
//! sections 9.5 and 9.5.2.
use engine::{
    css,
    html::parse,
    layout::{Paint, Scene},
    paint::Painter,
    styled,
};
use std::collections::HashSet;

#[path = "beside_floats/cases.rs"]
mod cases;

type Case = (
    &'static str,
    &'static str,
    &'static [(&'static str, f64, f64)],
);

const BASE: &str = "<!doctype html><style>*{font:16px/20px serif}body{margin:0;width:600px}\
    td{padding:0}table{border-spacing:0}</style>";

fn render(body: &str) -> Scene {
    let html = format!("{BASE}{body}");
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let painter = Painter::new().unwrap();
    styled::layout(&doc, &styles, 600., &painter.line_measure())
}

#[test]
fn authored_places_beside_floats() {
    let mut names = HashSet::new();
    let mut failed = Vec::new();
    for (name, body, words) in cases::CASES {
        assert!(names.insert(name) && !words.is_empty(), "{name}");
        let scene = render(body);
        let same = scene.runs.len() == words.len()
            && std::iter::zip(&scene.runs, words).all(|(run, (text, x, y))| {
                run.text.trim() == *text && (run.x - x).abs() < 0.01 && (run.y - y).abs() < 0.01
            });
        if !same {
            failed.push(name);
        }
    }
    println!("{} of {} matched", names.len() - failed.len(), names.len());
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn fills_stop_at_the_float_and_later_text_still_wraps() {
    let scene = render(
        "<i style='float:left;width:100px;height:90px;background:red'></i>\
        <div style='overflow:hidden;background:lime'>a</div>\
        <table style='background:blue'><tr><td>b</table>c",
    );
    let left: Vec<_> = scene
        .items
        .iter()
        .filter(|item| matches!(item.paint, Paint::Fill { .. }))
        .map(|item| item.bounds.x)
        .collect();
    // The float paints above the boxes beside it, so it comes last.
    assert_eq!(left, [100., 100., 0.]);
    assert!(scene.runs.iter().all(|run| run.x >= 100.));
}

#[test]
fn many_floats_and_boxes_stay_cheap() {
    let style = "<style>i{float:left;clear:left;width:3px;height:2px}\
        b{display:block;overflow:hidden;width:599px;height:1px}</style>";
    let time = |n: usize| {
        let page = format!("{style}{}{}", "<i></i>".repeat(n), "<b></b>".repeat(n));
        let start = std::time::Instant::now();
        assert!(render(&page).height >= n as f64);
        start.elapsed()
    };
    let (small, large) = (time(1_000), time(4_000));
    // Loose enough for a busy machine. 64 KiB of page holds fewer of each.
    assert!(large < small * 40 + std::time::Duration::from_millis(500));
}

#[test]
fn hostile_sizes_stay_finite() {
    for size in ["1e300px", "99999999%", "0.0000001px"] {
        let page = format!(
            "<i style='float:left;width:{size};height:{size};margin:{size}'></i>\
            <div style='overflow:hidden;width:{size};margin:{size}'>a</div>\
            <table style='width:{size}'><tr><td>b</table><br clear=all>c"
        );
        let scene = render(&page);
        assert!(
            scene
                .runs
                .iter()
                .all(|run| run.x.is_finite() && run.y.is_finite()),
            "{size}"
        );
    }
}
