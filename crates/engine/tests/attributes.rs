use engine::map::HashMap;
use engine::{
    css::{self, Computed, Length},
    html::{self, Document, NodeId, NodeKind},
    image::Images,
    layout::Rect,
    paint::{PaintError, Painter, View},
    styled,
};
use std::collections::HashSet;

const NAV: &str = "<nav lang=EN-us data-zone=top><a id=probe HREF='Guide.pdf' \
    class='quick\tJump\nnav' aria-current=page data-kind='A,b]c' title='Été &amp; Tea' \
    data-empty data-code='éclair' rel='NEXT help'></a></nav>";
const FORM: &str = "<form method=POST><input id=probe type=EMAIL required disabled='' \
    value='Team' aria-invalid=false name=contact data-state='open-now'></form>";

const LINKS: [(&str, bool); 24] = [
    ("[href]", true),
    ("[download]", false),
    ("[DATA-KIND]", true),
    ("a[aria-current=\"page\"]", true),
    ("[aria-current=PAGE]", false),
    ("[href='guide.pdf' I]", true),
    ("[href='guide.pdf']", false),
    ("[data-kind='A,b]c']", true),
    ("[title=\"Été & Tea\"]", true),
    ("[title='été & tea' i]", false),
    ("[data-empty='']", true),
    ("[missing='']", false),
    ("[class~=Jump]", true),
    ("[class~=jum]", false),
    ("[class~='quick Jump']", false),
    ("[class~='']", false),
    ("[rel~=next]", true),
    ("nav[LANG|=en] > a[href]", true),
    ("[data-zone] .nav[href^=Gui]", true),
    ("[href$='.PDF' i]", true),
    ("[href^='']", false),
    ("[href$='']", false),
    ("[data-code^=e]", false),
    ("[data-code$='éclair']", true),
];

const CONTROLS: [(&str, bool); 12] = [
    ("form[method=post] > input[required]", true),
    ("[disabled]", true),
    ("[disabled=disabled]", false),
    ("[type=email]", true),
    ("[type=email S]", false),
    ("[aria-invalid=true]", false),
    ("[value=team]", false),
    ("[name = 'CONTACT' i ]", true),
    ("[data-state|=open]", true),
    ("[data-state|=ope]", false),
    ("[data-state|=open-now]", true),
    ("[required][readonly]", false),
];

const REJECTED: [&str; 12] = [
    "a[]",
    "[href i]",
    "[href=]",
    "[href^ =x]",
    "[href!=x]",
    "[href=3]",
    "[href=x z]",
    "[href=x s i]",
    "[href=url(x)]",
    "[x|href]",
    r"[h\ref]",
    r"[href='a\b']",
];

fn find(doc: &Document, styles: &HashMap<NodeId, Computed>, name: &str) -> NodeId {
    *styles
        .keys()
        .find(|&&id| {
            matches!(
                &doc.get(id).unwrap().kind,
                NodeKind::Element { attributes, .. }
                    if attributes.get("id").is_some_and(|v| v == name)
            )
        })
        .unwrap()
}

#[test]
fn local_attribute_matrix() {
    let mut seen = HashSet::new();
    let mut failures = Vec::new();
    let links = LINKS.map(|(s, hit)| (NAV, s, true, hit));
    let controls = CONTROLS.map(|(s, hit)| (FORM, s, true, hit));
    let rejected = REJECTED.map(|s| (NAV, s, false, false));
    for (fixture, selector, valid, hit) in links.into_iter().chain(controls).chain(rejected) {
        assert!(seen.insert(selector));
        // The second subject distinguishes a valid miss from a dropped list.
        // The later height must survive even when recovery drops the whole rule.
        let source = format!(
            "<style>*{{width:7px}}#check,{selector}{{width:31px}}\
            *{{height:13px}}</style>{fixture}<div id=check></div>"
        );
        let doc = html::parse([source.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| panic!("unexpected lookup"));
        for (id, selected) in [("check", valid), ("probe", hit)] {
            let style = &styles[&find(&doc, &styles, id)];
            let width = if selected { 31. } else { 7. };
            if style.width() != Length::Px(width) || style.height() != Length::Px(13.) {
                failures.push((selector, id, style.width(), style.height()));
                break;
            }
        }
    }
    assert_eq!(seen.len(), 48);
    println!(
        "Local attributes selected=48 passed={} failed={} skipped=0",
        48 - failures.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn active_navigation_and_invalid_form_change_link_geometry_after_edits() {
    let source = "<style>body{margin:0}a{display:block;width:20px;height:8px;background:blue}\
        nav > [aria-current=page][href]{width:70px;background:red}\
        form[data-state=invalid] [class~=help]{width:52px;height:10px}</style>\
        <nav><a href=home id=home aria-current=page></a></nav>\
        <form id=signup data-state=ready><a href=help class='field help'></a></form>";
    let mut doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let home = find(&doc, &styles, "home");
    let form = find(&doc, &styles, "signup");
    let mut painter = Painter::new().unwrap();
    let view = View {
        width: 96,
        height: 24,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    for (active, state, width, help, height) in [
        ("page", "ready", 70., 20., 8.),
        ("false", "invalid", 20., 52., 10.),
    ] {
        doc.set_attribute(home, "aria-current", active).unwrap();
        doc.set_attribute(form, "data-state", state).unwrap();
        let styles = css::compute(&doc, &|_| None);
        let scene = styled::layout(&doc, &styles, 96., &|_, _| panic!("empty links"));
        assert_eq!(scene.links, ["home", "help"]);
        for (index, y, width, height) in [(0, 0., width, 8.), (1, 8., help, height)] {
            assert_eq!(
                scene.link_bounds(index),
                Some(Rect {
                    x: 0.,
                    y,
                    width,
                    height
                })
            );
            assert_eq!(scene.hit_test(width - 1., y), Some(index));
            assert_eq!(scene.hit_test(width, y), None);
        }
        let images = Images::default();
        assert_eq!(
            painter.render_with_cancel(&scene, &images, view, || true),
            Err(PaintError::Cancelled)
        );
        let frame = painter.render(&scene, &images, view).unwrap();
        let color = if active == "page" {
            [255, 0, 0, 255]
        } else {
            [0, 0, 255, 255]
        };
        assert_eq!(frame[..4], color);
        assert_eq!(frame[4 * width as usize..][..4], [255; 4]);
    }
}
