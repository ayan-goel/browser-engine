use engine::map::HashMap;
use engine::{
    css::{self, Length},
    html::{self, Document, NodeId, NodeKind},
    image::Images,
    paint::{PaintError, Painter, View},
    styled,
};
use std::collections::HashSet;

const SHELVES: &str = "<main><nav class=front>text<a id=a class=pick data-key='X,Y'></a>\
    <!--gap--><a id=b hidden></a><a id=c class='pick last' data-key='end)'></a></nav>\
    <nav><a id=d class=last data-key='x,y'></a></nav></main><aside id=check></aside>";

// Letters give the exact set of matching links. A valid miss still styles
// the independent check element, which distinguishes it from rule rejection.
const MATCH: [(&str, &str); 29] = [
    ("a:not(nav > a)", ""),
    ("a:not(nav a, .last)", ""),
    ("a:not(:is(.last,nav a))", ""),
    ("a:not(:where(:has(.pick)))", "abcd"),
    ("a:not(:is())", "abcd"),
    (":is(#a, #d)", "ad"),
    (":where(.pick,.last)", "acd"),
    ("a:not(.pick, .last)", "b"),
    ("a:IS(*, #absent)", "abcd"),
    ("a:WhErE(:only-child, [hidden])", "bd"),
    ("a:NOT(*, .pick)", ""),
    ("a:is(:first-child,:nth-child(-n+2))", "abd"),
    ("a:where(:last-child):not(:only-child)", "c"),
    ("a:is(.pick.last, [data-key='X,Y'])", "ac"),
    ("a:not([data-key='X,Y' i], [hidden])", "c"),
    ("a:where([data-key='end)'], #b)", "bc"),
    (":is(.last,#a)[data-key='x,y' s]", "d"),
    ("[data-key]:not(.last)", "a"),
    ("a:is(.pick,.last):is(:last-child,[hidden])", "cd"),
    ("a:not(#a):not(#b,#d)", "c"),
    (":where(:root) main > :is(nav.front) a", "abc"),
    ("nav:not(:first-child) > :where(a.last)", "d"),
    (":is(nav:nth-child(odd),aside) > a:not(.last)", "ab"),
    ("a:is(:where(.last),:not(.pick))", "bcd"),
    ("a:not(:is(.pick, :only-child))", "b"),
    ("a:where(:not(:not(.pick)),#b)", "abc"),
    ("a:is(:not(:where(:is(#a,#b))),#a)", "acd"),
    ("a:not(:is(:first-child,.pick),:where([hidden]))", ""),
    ("a:is( /**/ .pick, /* , */ :only-child )", "acd"),
];

const FORGIVING: [(&str, &str); 12] = [
    ("a:is(:unknown, #c)", "c"),
    ("a:where(.last, ::before)", "cd"),
    ("a:is(.pick > a,#d)", "d"),
    ("a:where(.pick a, #b)", "b"),
    ("a:is([hidden],:nth-child(2 of a))", "b"),
    ("a:is([data-key*=X],#a)", "a"),
    ("a:where(:bad(#a,#d),#c)", "c"),
    ("a:is(:not(#d, :bad), .pick)", "ac"),
    ("a:is(, #d,,)", "d"),
    ("a:where()", ""),
    ("a:is(:bad,::after)", ""),
    ("a:is(.last?,.pick#123)", ""),
];

const REJECT: [&str; 7] = [
    "a:not()",
    "a:not(, .pick)",
    "a:not(#a,)",
    "a:not(.last,:bad)",
    "a:not(+ a)",
    "a:is(.pick)junk",
    "a:where (#d)",
];

fn named(doc: &Document, ids: impl Iterator<Item = NodeId>) -> HashMap<String, NodeId> {
    ids.filter_map(|id| {
        let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
            return None;
        };
        Some((attributes.get("id")?.clone(), id))
    })
    .collect()
}

#[test]
fn local_selector_list_matrix() {
    let valid = MATCH
        .into_iter()
        .chain(FORGIVING)
        .map(|(s, hits)| (s, Some(hits)));
    let mut seen = HashSet::new();
    let mut failures = Vec::new();
    for (selector, hits) in valid.chain(REJECT.map(|s| (s, None))) {
        assert!(seen.insert(selector), "duplicate {selector}");
        let source = format!(
            "<style>*{{width:3px}}#check,{selector}{{width:17px}}*{{height:6px}}</style>{SHELVES}"
        );
        let doc = html::parse([source.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| panic!("unexpected lookup"));
        let ids = named(&doc, styles.keys().copied());
        for key in ["a", "b", "c", "d", "check"] {
            let matched = hits.is_some_and(|s| key == "check" || s.contains(key));
            let width = Length::Px(if matched { 17. } else { 3. });
            let actual = &styles[&ids[key]];
            if actual.width() != width || actual.height() != Length::Px(6.) {
                failures.push((selector, key, width, actual.width(), actual.height()));
                break;
            }
        }
    }
    assert_eq!(seen.len(), 48);
    println!(
        "Local selector_lists selected=48 passed={} failed={} skipped=0",
        48 - failures.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn edited_exclusions_and_positions_change_painted_link_extents() {
    let source = "<style>body{margin:0}nav,a{display:block}a{width:5px;height:3px;background:blue}\
        a:is(:first-child,[wide]):not([mute],.off){width:9px;background:red}</style>\
        <nav id=bar><a id=x href=x></a><a id=y href=y></a></nav>";
    let mut doc = html::parse([source.as_bytes()], None).unwrap();
    let ids = named(&doc, css::compute(&doc, &|_| None).into_keys());
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = View {
        width: 10,
        height: 6,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    for (edit, order, widths) in [
        (0, ["x", "y"], [9, 5]),
        (1, ["x", "y"], [9, 9]),
        (2, ["y", "x"], [9, 5]),
        (3, ["y", "x"], [5, 5]),
    ] {
        if edit == 1 {
            doc.set_attribute(ids["y"], "wide", "").unwrap();
        } else if edit == 2 {
            doc.append_child(ids["bar"], ids["x"]).unwrap();
        } else if edit == 3 {
            doc.set_attribute(ids["y"], "mute", "").unwrap();
        }
        assert!(doc.take_dirty());
        let styles = css::compute(&doc, &|_| None);
        let scene = styled::layout(&doc, &styles, 10., &|_, _| panic!("empty links"));
        assert_eq!(scene.links, order);
        assert_eq!(
            painter.render_with_cancel(&scene, &images, view, || true),
            Err(PaintError::Cancelled)
        );
        let pixels = painter.render(&scene, &images, view).unwrap();
        for (i, width) in widths.into_iter().enumerate() {
            assert_eq!(styles[&ids[order[i]]].width(), Length::Px(width as f64));
            let y = i * 3;
            assert_eq!(scene.hit_test(width as f64 - 1., y as f64), Some(i));
            assert_eq!(scene.hit_test(width as f64, y as f64), None);
            let expected = if width == 9 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            };
            let offset = (y * 10 + width - 1) * 4;
            assert_eq!(pixels[offset..offset + 4], expected);
            assert_eq!(pixels[offset + 4..offset + 8], [255; 4]);
        }
    }
}
