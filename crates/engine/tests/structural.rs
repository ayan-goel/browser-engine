use engine::map::HashMap;
use engine::{
    css::{self, Computed, Length},
    html::{self, Document, NodeId, NodeKind},
    image::Images,
    paint::{PaintError, Painter, View},
    styled,
};
use std::collections::HashSet;

const LIST: &str = "<ul>intro<!--lead--><li id=a></li>\n<li id=b hidden></li>\
    <li id=c class=hot></li>gap<li id=d></li><!--note--><li id=e></li>\
    <li id=f></li>tail</ul>";
const TABLE: &str = "<table><tbody><!--lead--><tr><td id=a></td><td id=b></td></tr>\
    <tr>text<td id=c></td><td id=d></td></tr>\n</tbody>\
    <tbody><tr><td id=e></td><td id=f></td></tr></tbody></table>";

// Each letter names an element whose width must change. A valid miss
// still accepts the independent #check arm, unlike a rejected list.
const ITEMS: [(&str, &str); 24] = [
    ("li:first-child", "a"),
    ("li:LAST-child", "f"),
    ("li:only-child", ""),
    ("li:nth-child(oDd)", "ace"),
    ("li:nth-child(EVEN)", "bdf"),
    ("li:nth-child( 3 )", "c"),
    ("li:nth-child(+02)", "b"),
    ("li:nth-child(0)", ""),
    ("li:nth-child(-1)", ""),
    ("li:nth-child(n)", "abcdef"),
    ("li:nth-child(+N + 4)", "def"),
    ("li:nth-child(-n+3)", "abc"),
    ("li:nth-child(2n)", "bdf"),
    ("li:nth-child(2n+1)", "ace"),
    ("li:nth-child(3n - 2)", "ad"),
    ("li:nth-child(-2N + 6)", "bdf"),
    ("li:nth-child(0n+4)", "d"),
    ("li:nth-child(-3n-1)", ""),
    ("li:nth-child(+2n-0)", "bdf"),
    ("ul > :nth-child(3).hot", "c"),
    ("[hidden]:nth-child(2)", "b"),
    ("li:nth-child(odd):nth-child(n+2)", "ce"),
    ("li:first-child:last-child", ""),
    (
        ":root:only-child body:last-child ul:first-child > li",
        "abcdef",
    ),
];

const CELLS: [(&str, &str); 8] = [
    ("tr:nth-child(even) > td", "cd"),
    ("tr:nth-child(odd) td:last-child", "bf"),
    ("tbody:last-child td:first-child", "e"),
    ("tr:only-child > td", "ef"),
    ("tbody:first-child > tr:last-child > td", "cd"),
    ("tbody:nth-child(2) :nth-child(2)", "f"),
    ("td:nth-child(-n + 1)", "ace"),
    ("tr:only-child td:only-child", ""),
];

const INVALID: [&str; 16] = [
    "li:first-child()",
    "li:only-child(x)",
    "li::last-child",
    "li:nth-child",
    "li:nth-child()",
    "li:nth-child (2)",
    "li:nth-child(2 n)",
    "li:nth-child(2n 1)",
    "li:nth-child(- n+3)",
    "li:nth-child(n+-1)",
    "li:nth-child(1.0)",
    "li:nth-child(1e0)",
    "li:nth-child(odd,even)",
    "li:nth-child(2 of .hot)",
    "li:nth-child(calc(2))",
    "li:nth-child(1000001n+1)",
];

fn named(doc: &Document, styles: &HashMap<NodeId, Computed>) -> HashMap<String, NodeId> {
    styles
        .keys()
        .filter_map(|&id| {
            let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
                return None;
            };
            Some((attributes.get("id")?.clone(), id))
        })
        .collect()
}

#[test]
fn local_structural_matrix() {
    let items = ITEMS.map(|(s, hits)| (LIST, s, Some(hits)));
    let cells = CELLS.map(|(s, hits)| (TABLE, s, Some(hits)));
    let invalid = INVALID.map(|s| (LIST, s, None));
    let mut seen = HashSet::new();
    let mut failures = Vec::new();
    for (body, selector, hits) in items.into_iter().chain(cells).chain(invalid) {
        assert!(seen.insert(selector));
        let html = format!(
            "<!doctype html><!--start--><style>*{{width:7px}}#check,{selector}{{width:23px}}\
            *{{height:11px}}</style>{body}<aside id=check></aside>"
        );
        let doc = html::parse([html.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| panic!("unexpected lookup"));
        let names = named(&doc, &styles);
        for key in ["a", "b", "c", "d", "e", "f", "check"] {
            let matched = hits.is_some_and(|ids| key == "check" || ids.contains(key));
            let expected = Length::Px(if matched { 23. } else { 7. });
            let actual = &styles[&names[key]];
            if actual.width() != expected || actual.height() != Length::Px(11.) {
                failures.push((selector, key, actual.width(), actual.height()));
                break;
            }
        }
    }
    assert_eq!(seen.len(), 48);
    println!(
        "Local structural selected=48 passed={} failed={} skipped=0",
        48 - failures.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn moving_links_restarts_each_parent_and_restyles_existing_siblings() {
    let source = "<style>body{margin:0}nav,a{display:block}a{height:4px;width:10px;background:white}\
        a:first-child{width:20px}a:last-child{width:30px}a:only-child{width:40px}\
        nav:nth-child(2) a{background:blue}nav a:nth-child(2n){background:red}</style>\
        <nav id=left><a id=a href=a></a><!--gap--><a id=b href=b></a></nav>\
        <nav id=right><a id=c href=c></a></nav>";
    let mut doc = html::parse([source.as_bytes()], None).unwrap();
    let ids = named(&doc, &css::compute(&doc, &|_| None));
    let mut painter = Painter::new().unwrap();
    let view = View {
        width: 48,
        height: 12,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let images = Images::default();
    for (order, widths, colors) in [
        (
            ["a", "b", "c"],
            [20, 30, 40],
            [0xffffffff, 0xff0000ff, 0x0000ffff],
        ),
        (
            ["b", "c", "a"],
            [40, 20, 30],
            [0xffffffff, 0x0000ffff, 0xff0000ff],
        ),
    ] {
        if order[0] == "b" {
            doc.append_child(ids["right"], ids["a"]).unwrap();
        }
        assert!(doc.take_dirty());
        let styles = css::compute(&doc, &|_| None);
        let scene = styled::layout(&doc, &styles, 48., &|_, _| panic!("empty links"));
        assert_eq!(scene.links, order);
        assert_eq!(
            painter.render_with_cancel(&scene, &images, view, || true),
            Err(PaintError::Cancelled)
        );
        let frame = painter.render(&scene, &images, view).unwrap();
        for (index, width) in widths.into_iter().enumerate() {
            let y = index * 4;
            assert_eq!(scene.hit_test(width as f64 - 1., y as f64), Some(index));
            assert_eq!(scene.hit_test(width as f64, y as f64), None);
            let start = y * 48 * 4;
            let color: u32 = colors[index];
            assert_eq!(frame[start..start + 4], color.to_be_bytes());
        }
    }
    doc.remove(ids["c"]).unwrap();
    assert!(doc.take_dirty());
    let styles = css::compute(&doc, &|_| None);
    assert!(!styles.contains_key(&ids["c"]));
    assert_eq!(styles[&ids["a"]].width(), Length::Px(40.));
}
