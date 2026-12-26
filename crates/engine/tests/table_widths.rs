//! How a table shares its width between columns. One observation is a table
//! whose cells must start at coordinates that Chrome shares.
use engine::{css, html::parse, layout::Scene, paint::Painter, styled};
use std::collections::HashSet;

#[path = "table_widths/cases.rs"]
mod cases;

type Case = (&'static str, &'static str, &'static [(&'static str, f64)]);

const BASE: &str = "<!doctype html><style>*{font:16px/20px serif}body{margin:0;width:600px}\
    td{padding:0}table{border-spacing:0}</style>";

fn render(body: &str, width: f64) -> Scene {
    let html = format!("{BASE}{body}");
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let painter = Painter::new().unwrap();
    styled::layout(&doc, &styles, width, &painter.line_measure())
}

#[test]
fn authored_table_widths() {
    let mut names = HashSet::new();
    let mut failed = Vec::new();
    for (name, body, cells) in cases::CASES {
        assert!(names.insert(name) && !cells.is_empty(), "{name}");
        let scene = render(body, 600.);
        let same = cells.iter().all(|(word, x)| {
            scene
                .runs
                .iter()
                .find(|run| run.text.split(' ').next() == Some(word))
                .is_some_and(|run| (run.x - x).abs() < 0.01)
        });
        if !same {
            failed.push(name);
        }
    }
    println!("{} of {} matched", names.len() - failed.len(), names.len());
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn columns_add_up_to_the_table_at_every_width() {
    let cells = "<td style='width:30%'>a<td style='width:120px'>b<td>some longer text<td style='width:20%'>d";
    let page = format!("<table style='width:100%'><tr>{cells}<tr><td colspan=3>e<td>f</table>");
    let edge = |scene: &Scene, word: &str| scene.runs.iter().find(|r| r.text == word).unwrap().x;
    for width in 250..600 {
        let html = page.replace("width:100%", &format!("width:{width}px"));
        let scene = render(&html, 600.);
        // The last column keeps its fifth, so the first three fill the rest.
        let last = f64::from(width) * 0.8;
        assert!((edge(&scene, "d") - last).abs() < 0.01, "{width}");
        assert_eq!(edge(&scene, "d"), edge(&scene, "f"));
    }
}

#[test]
fn hostile_widths_stay_finite() {
    for size in ["1e300px", "99999999%", "0", "-5px", "0.0000001%"] {
        let page = format!(
            "<table style='width:{size}'><colgroup style='width:{size}'><col><col style='width:{size}'>\
             </colgroup><tr><td style='width:{size}'>a<td colspan=900 style='width:{size}'>b<td>c\
             <tr><td>d</table>"
        );
        let scene = render(&page, 600.);
        assert!(scene.runs.iter().all(|run| run.x.is_finite()), "{size}");
    }
}

#[path = "table_widths/spanning.rs"]
mod spanning;
