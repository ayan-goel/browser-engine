//! Original geometry cases with equal advances so widths and row breaks
//! do not depend on installed fonts or the host.
use engine::{
    css, html,
    layout::{Paint, Scene},
    styled,
};

fn layout(body: &str) -> Scene {
    let source = format!(
        "<!doctype html><style>body{{margin:0;font:10px/10px serif}}a{{width:20px;height:10px}}</style>{body}"
    );
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 120., &|s, _| s.len() as f64 * 5.)
}

fn row(container: &str, orders: [&str; 3]) -> Scene {
    let [a, b, c] = orders;
    layout(&format!(
        "<div style='{container}'><a href=a style='order:{a}'>A</a>\
        <a href=b style='order:{b}'>B</a><a href=c style='order:{c}'>C</a></div>"
    ))
}

fn paint(scene: &Scene) -> String {
    scene
        .items
        .iter()
        .filter_map(|item| match item.paint {
            Paint::Text { run, .. } | Paint::StretchedText { run, .. } => {
                Some(scene.runs[run].text.as_str())
            }
            _ => None,
        })
        .collect()
}

fn reading(scene: &Scene) -> String {
    scene.runs.iter().map(|r| r.text.as_str()).collect()
}

#[test]
fn visual_order_controls_wrapping_while_reading_and_focus_follow_source() {
    for (css, expected) in [
        ("display:flex", [(40., 0.), (0., 0.), (20., 0.)]),
        (
            "display:flex;flex-direction:row-reverse",
            [(60., 0.), (100., 0.), (80., 0.)],
        ),
        (
            "display:flex;flex-wrap:wrap;width:40px",
            [(0., 10.), (0., 0.), (20., 0.)],
        ),
        (
            "display:flex;flex-direction:column",
            [(0., 20.), (0., 0.), (0., 10.)],
        ),
        (
            "display:flex;flex-direction:column-reverse",
            [(0., 0.), (0., 20.), (0., 10.)],
        ),
        ("display:grid", [(0., 20.), (0., 0.), (0., 10.)]),
        (
            "display:grid;grid-template-columns:20px 20px",
            [(0., 10.), (0., 0.), (20., 0.)],
        ),
    ] {
        let scene = row(css, ["2", "-1", "-1"]);
        assert_eq!(scene.links, ["a", "b", "c"], "{css}");
        assert_eq!(reading(&scene), "ABC", "{css}");
        assert_eq!(paint(&scene), "BCA", "{css}");
        for (i, (x, y)) in expected.into_iter().enumerate() {
            let hit = scene.link_bounds(i).unwrap();
            assert_eq!((hit.x, hit.y), (x, y), "{css} {i}");
            assert_eq!(scene.hit_test(x + 1., y + 1.), Some(i), "{css}");
            assert_eq!(scene.runs[i].link, Some(i));
        }
    }
}

#[test]
fn later_paint_wins_an_overlap_even_when_the_element_is_first() {
    let scene = layout(
        "<div style='display:grid;grid-template-columns:20px'>\
      <a href=a style='grid-column:1;grid-row:1;order:2;background:red'>A</a>\
      <a href=b style='grid-column:1;grid-row:1;order:1;background:blue'>B</a></div>",
    );
    assert_eq!(scene.hit_test(10., 5.), Some(0));
    assert_eq!(reading(&scene), "AB");
    assert_eq!(paint(&scene), "BA");
}

#[test]
fn anonymous_text_stays_grouped_and_contents_contributes_its_children() {
    let scene = layout(
        "<div style='display:flex'><a href=x style='order:3'>A</a>B\
      <span style='display:contents;order:5'>C<a href=y style='order:-1'>D</a></span>E</div>",
    );
    assert_eq!(reading(&scene), "ABCDE");
    assert_eq!(paint(&scene), "DBCEA");
    assert_eq!(scene.links, ["x", "y"]);
}

#[test]
fn a_nested_reorder_does_not_change_surrounding_text() {
    let scene = layout(
        "P<div style='display:flex'><div style='display:flex;order:3'>\
        <a href=a style='order:1'>A</a><a href=b>B</a></div>\
        <div style='order:2;display:grid'><a href=c style='order:1'>C</a>\
        <a href=d>D</a></div></div>Q",
    );
    assert_eq!(reading(&scene), "PABCDQ");
    assert_eq!(paint(&scene), "PDCBAQ");
    assert_eq!(scene.links, ["a", "b", "c", "d"]);
}

#[test]
fn order_accepts_signed_integers_and_uses_the_cascade() {
    for (css, expected) in [
        ("-2", "ABC"),
        ("2", "BCA"),
        ("2147483647", "BCA"),
        ("-2147483648", "ABC"),
        ("2;order:1.5", "BCA"),
        ("2;order:2px", "BCA"),
        ("2;order:1 2", "BCA"),
        ("2;order:unset", "ABC"),
        ("2;order:initial", "ABC"),
        ("2;order:revert", "ABC"),
        ("var(--n);--n:4", "BCA"),
        ("inherit", "BCA"),
    ] {
        let scene = row("display:flex;order:8", [css, "0", "0"]);
        assert_eq!(paint(&scene), expected, "{css}");
    }
    assert_eq!(paint(&row("display:block", ["5", "3", "1"])), "ABC");
}

#[test]
fn duplicate_targets_and_multiple_runs_have_one_logical_owner() {
    let scene = layout(
        "<div style='display:grid;grid-auto-rows:20px'><div id=top style='order:2'>\
        A<b>B</b>C</div><div id=top style='order:-2'>D</div><div></div></div>",
    );
    assert_eq!(reading(&scene), "ABCD");
    assert_eq!(paint(&scene), "DABC");
    assert_eq!(scene.anchors["top"], 40.);
}

#[test]
fn large_tie_groups_keep_source_indices_and_move_each_run_once() {
    let mut page = String::from("<section style='display:flex;flex-direction:column'>");
    for i in 0..600 {
        page += &format!("<div style='order:{}'><a href='k{i}'>X</a></div>", i % 3);
    }
    page += "</section>";
    let scene = layout(&page);
    assert_eq!(scene.runs.len(), 600);
    assert_eq!(scene.links.len(), 600);
    for (i, run) in scene.runs.iter().enumerate() {
        assert_eq!(run.link, Some(i));
        assert_eq!(scene.links[i], format!("k{i}"));
        let rank = i / 3 + (i % 3) * 200;
        assert_eq!(run.y, rank as f64 * 10.);
    }
}
