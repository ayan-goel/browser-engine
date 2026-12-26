//! Bounds and interactions around the counted cases.
use super::{BASE, render};
use engine::{css, html::parse, layout::Paint, styled};
use std::cell::Cell;

/// Text measurements of a page shell this many flexible columns deep.
fn measured(depth: usize) -> usize {
    let html = format!(
        "<style>div{{display:flex;flex-direction:column;flex:1}}</style>\
         <main style='display:flex;flex-direction:column;min-height:900px'>{}x<i>y</i>",
        "<div>".repeat(depth)
    );
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let calls = Cell::new(0);
    styled::layout(&doc, &styles, 320., &|text, _| {
        calls.set(calls.get() + 1);
        text.len() as f64 * 8.
    });
    calls.get()
}

#[test]
fn nested_second_passes_stay_bounded() {
    // Every level is taller than its contents and asks for another pass.
    // Without the bounds the innermost words would double at each one.
    assert!(measured(3) < 100, "{}", measured(3));
    assert!(measured(200) < 1500, "{}", measured(200));
}

#[test]
fn a_second_pass_repeats_no_link_target_or_paint() {
    let card = "display:flex;flex-direction:column";
    let scene = render(&format!(
        "{BASE}<div style='display:flex'><div style='{card}'><a href=one id=t>a</a>\
         <a href=two style='margin-top:auto'>b</a></div><div><a href=three>c</a><br>d<br>e</div></div>"
    ));
    assert_eq!(scene.links, ["one", "two", "three"]);
    let texts: Vec<_> = scene.runs.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(texts, ["a", "b", "c", "d", "e"]);
    let painted = scene.items.iter();
    let painted = painted.filter(|item| matches!(item.paint, Paint::Text { .. }));
    assert_eq!(painted.count(), 5);
    assert_eq!(scene.anchors["t"], 0.);
}

#[test]
fn a_legend_parts_only_its_own_top_border() {
    let page = "<!doctype html><body style='margin:0;font:16px/20px serif'>\
        <fieldset style='border-color:red'><legend>ab</legend>c</fieldset>";
    let red = |html: &str| {
        let mut bounds: Vec<_> = render(html)
            .items
            .iter()
            .filter(|item| item.paint == Paint::Fill { color: 0xff0000ff })
            .map(|item| item.bounds)
            .collect();
        bounds.sort_by(|a, b| (a.y, a.x).partial_cmp(&(b.y, b.x)).unwrap());
        bounds
    };
    let parted = red(page);
    let whole = red(&page.replace("legend", "p"));
    assert_eq!((parted.len(), whole.len()), (5, 4));
    let [left, right] = [parted[0], parted[1]];
    // The 20 px title leaves nine pixels above the two of the border.
    assert_eq!((left.y, right.y, left.height), (9., 9., 2.));
    assert!(left.x + left.width < right.x);
    assert_eq!(right.x + right.width, whole[0].x + whole[0].width);
}

#[test]
fn hidden_break_marks_leave_the_text() {
    let scene = render("<p>soft&shy;ly zero&#8203;width");
    let texts: Vec<_> = scene.runs.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(texts, ["softly zerowidth"]);
}

#[test]
fn hostile_values_stay_finite() {
    for value in ["1e300px", "-1e300px", "99999999%", "0"] {
        let scene = render(&format!(
            "<div style='display:flex;min-height:{value}'><div style='display:flex;flex-direction:column'>\
             <img width=1 height=9999999 style='width:{value};vertical-align:{value}'>\
             <b style='flex:1;height:{value}'>a-b</b></div></div><fieldset style='padding:{value}'>\
             <legend style='margin:{value}'>c</legend>d</fieldset>"
        ));
        let finite = |n: f64| n.is_finite();
        assert!(finite(scene.height), "{value}");
        assert!(
            scene.runs.iter().all(|r| finite(r.x) && finite(r.y)),
            "{value}"
        );
    }
}
