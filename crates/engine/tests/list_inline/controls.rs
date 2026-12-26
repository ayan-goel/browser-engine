//! Ownership, hits, bounded ink, rollback and hostile input.
use super::*;
use engine::css::{Display, VerticalAlign};
use engine::html::NodeKind;

fn style(html: &str, id: &str) -> css::Computed {
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let (_, style) = styles
        .iter()
        .find(|(node, _)| {
            matches!(doc.get(**node).map(|n| &n.kind),
                Some(NodeKind::Element { attributes, .. }) if attributes.get("id").is_some_and(|v| v == id))
        })
        .unwrap();
    style.clone()
}

#[test]
fn markers_are_text_that_the_document_lacks() {
    for position in ["outside", "inside"] {
        let html = format!(
            "{STANDARD}{BASE}<ol style='list-style-position:{position}'><li><a href=x>A</a><li>B</ol>"
        );
        let scene = render(&html, 320.);
        let own: String = scene
            .runs
            .iter()
            .filter(|run| !run.generated())
            .map(|run| run.text.as_str())
            .collect();
        let marks: Vec<_> = scene.runs.iter().filter(|run| run.generated()).collect();
        assert_eq!(own, "AB", "{position}");
        assert_eq!(marks.len(), 2);
        // The label stays a run, so accessibility still reads it in order.
        assert!(scene.runs[0].generated() && scene.runs[0].text.starts_with("1."));
        // A link inside the item does not own the item's marker.
        assert_eq!(marks[0].link, None);
        assert_eq!(scene.hit_test(marks[0].x + 1., marks[0].y + 5.), None);
        assert!(marks.iter().all(|run| run.rendered() == run.text));
    }
}

#[test]
fn hidden_items_count_but_show_no_marker() {
    let html = format!("{STANDARD}{BASE}<ol><li style='visibility:hidden'>A<li>B</ol>");
    let texts: Vec<_> = render(&html, 320.)
        .runs
        .into_iter()
        .map(|r| r.text)
        .collect();
    assert_eq!(texts, ["2.", "B"]);
}

#[test]
fn rollback_returns_to_the_html_values() {
    let html = "<sup id=a style='vertical-align:4px;vertical-align:revert'></sup>\
        <ul id=b type=square style='list-style:none inside;list-style:revert'></ul>\
        <li id=c style='list-style-position:outside;list-style-position:revert'></li>";
    assert_eq!(style(html, "a").vertical_align(), VerticalAlign::Super);
    let list = style(html, "b");
    assert_eq!(list.list_style_type, css::ListStyleType::Disc);
    assert!(!list.list_inside());
    // Without a document type a stray item starts inside.
    let item = style(html, "c");
    assert!(item.list_inside() && item.display == Display::ListItem);
}

#[test]
fn an_empty_item_leaves_its_marker_and_a_picture_keeps_the_top() {
    let html = format!(
        "{STANDARD}{BASE}<ul style='margin:0'><li><li><div></div>A<li><table><tr><td style='padding:9px'>B</table>C</ul>"
    );
    let scene = render(&html, 320.);
    let at: Vec<_> = scene.runs.iter().map(|r| (r.text.as_str(), r.y)).collect();
    assert_eq!(
        at,
        [
            ("•", 0.),
            ("•", 20.),
            ("A", 20.),
            ("•", 40.),
            ("B", 51.),
            ("C", 82.)
        ]
    );
}

#[test]
fn a_dropped_marker_never_joins_a_later_line() {
    // The inner item closes without a line, then its parent gets one.
    let html = format!("{STANDARD}{BASE}<ul style='margin:0'><li><ul><li></ul>A</ul>");
    let scene = render(&html, 320.);
    let at: Vec<_> = scene.runs.iter().map(|r| (r.text.as_str(), r.y)).collect();
    assert_eq!(at, [("•", 20.), ("◦", 0.), ("A", 20.)]);
}

#[test]
fn thick_lines_stay_within_the_ink_that_clipping_assumes() {
    // Paint the page in short windows. Skipping a run whose line still
    // reaches into a window would leave a seam.
    let html = format!(
        "{STANDARD}<style>body{{margin:40px 0;line-height:0;font-size:20px}}</style>\
         <span style='text-decoration:underline overline line-through 900px red'>AB</span>"
    );
    let scene = render(&html, 160.);
    let mut painter = Painter::new().unwrap();
    let mut draw = |height, top| {
        let view = View {
            width: 160,
            height,
            scroll: 0.,
            scale: 1.5,
            focus: None,
        };
        painter
            .render_window(&scene, &Images::default(), view, top)
            .unwrap()
    };
    let whole = draw(160, 0);
    let bands: Vec<u8> = (0..40).flat_map(|n| draw(4, 4 * n)).collect();
    assert!(whole == bands);
    // Three strokes of at most one em each, not 900 px.
    let red = whole
        .chunks(4 * 160)
        .filter(|row| row[..4] == [255, 0, 0, 255]);
    assert!((30..=90).contains(&red.count()));
}

#[test]
fn transforms_scale_the_strokes_with_their_text() {
    let page = |style: &str, size: &str| {
        format!(
            "{STANDARD}<style>body{{margin:0;line-height:2}}</style><div style='{style}'>\
             <span style='font-size:{size};text-decoration:line-through {} red'>A</span></div>",
            if size == "16px" { "3px" } else { "6px" }
        )
    };
    let red = |html: &str| {
        let rgba = pixels(&render(html, 160.), 160);
        rgba.chunks(4 * 160)
            .filter(|row| row[4 * 2..4 * 3] == [255, 0, 0, 255])
            .count()
    };
    assert_eq!(red(&page("", "16px")), 3);
    assert_eq!(red(&page("transform:scale(2);width:10px", "16px")), 6);
    assert_eq!(red(&page("", "32px")), 6);
}

#[test]
fn hostile_values_stay_finite_and_bounded() {
    let deep = "<sup style='vertical-align:1e300px'>".repeat(120);
    let lists = "<ol reversed>".repeat(120);
    let html = format!(
        "{STANDARD}{BASE}{deep}A</sup>{}<div>{lists}<li>B</div>\
         <ol start=2147483647 type=a><li>C<li>D</ol>\
         <s style='text-decoration-thickness:1e300em'>E</s>",
        "</sup>".repeat(119)
    );
    let scene = render(&html, 320.);
    assert!(scene.height.is_finite());
    assert!(
        scene
            .runs
            .iter()
            .all(|r| r.y.is_finite() && r.x.is_finite())
    );
    let next = render(&format!("{STANDARD}{BASE}<ul><li>A</ul>"), 320.);
    assert_eq!(next.runs.len(), 2);
}

#[test]
fn repeated_class_spellings_reuse_one_bucket() {
    // Eight letters have 256 spellings. Each would add every rule again if
    // the index did not recognize them as one class.
    let rules = ".abcdefgh{color:red}".repeat(2000);
    let class: Vec<String> = (0..256)
        .map(|n| {
            "abcdefgh"
                .chars()
                .enumerate()
                .map(|(i, c)| {
                    if n >> i & 1 == 1 {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    }
                })
                .collect()
        })
        .collect();
    let html = format!(
        "<style>{rules}</style><b id=x class='{}'>A</b>",
        class.join(" ")
    );
    assert_eq!(style(&html, "x").color, 0xff0000ff);
}
