//! Interactions beyond the counted fragments. These add no observations.
use super::{render, unmarked};
use engine::{css, html::parse, styled};

fn texts(rules: &str, body: &str) -> Vec<(String, bool)> {
    let scene = render(rules, body);
    let runs = scene.runs.iter();
    runs.map(|r| (r.text.clone(), r.generated())).collect()
}

fn made(rules: &str, body: &str) -> String {
    let runs = texts(rules, body);
    runs.into_iter().filter(|r| r.1).map(|r| r.0).collect()
}

#[test]
fn only_content_with_text_or_an_empty_string_makes_a_box() {
    let block = "display:block;height:20px";
    for (content, height) in [
        ("content:''", 20.),
        ("content:none", 0.),
        ("content:normal", 0.),
        ("content:inherit", 0.),
        ("color:red", 0.),
        ("content:'';display:none", 0.),
        ("content:'';content:none", 0.),
        ("content:''!important;content:none", 20.),
        ("content:'';content:'a' url(x)", 20.),
    ] {
        let scene = render(&format!("div::after{{{block};{content}}}"), "<div></div>");
        assert_eq!(scene.height, height, "{content}");
    }
}

#[test]
fn unsupported_values_leave_the_earlier_declaration() {
    for bad in [
        "open-quote",
        "url(x.png)",
        "'a' / 'alt'",
        "attr(id type(<number>))",
        "attr(id, 'x')",
        "attr(a|b)",
        "attr()",
        "counters(n, '.')",
        "counter(n, upper-roman)",
        "counter(list-item)",
        "counter()",
        "counter(n m)",
        "leader('.')",
        "'a' none",
        "'unterminated",
        "",
        "'a', 'b'",
        "3px",
    ] {
        let rules = format!("p::before{{content:'ok'}}p::before{{content:{bad}}}");
        assert_eq!(made(&rules, "<p id=n>x"), "ok", "{bad}");
    }
    let seventeen = "'a' ".repeat(17);
    let rules = format!("p::before{{content:'ok';content:{seventeen}}}");
    assert_eq!(made(&rules, "<p>x"), "ok");
    let long = "a".repeat(4097);
    let rules = format!("p::before{{content:'ok';content:'{long}'}}");
    assert_eq!(made(&rules, "<p>x"), "ok");
}

#[test]
fn selectors_keep_their_cascade_and_reject_other_pseudo_elements() {
    let body = "<main><p class=c id=i>x</p></main>";
    for (selector, wins) in [
        ("p:before", true),
        ("P::BEFORE", true),
        ("::before", false),
        ("main > ::before", true),
        ("main ::before", true),
        ("* > p::before", true),
        ("main p.c::before", true),
        (".c::before,b::after", true),
        ("p::before:hover", false),
        ("p::before b", false),
        ("p::before::after", false),
        ("p:::before", false),
        ("p: :before", false),
        (":not(p::before)", false),
        ("p::before,p::nothing", false),
        ("p::first-line", false),
    ] {
        // The first rule has the weight of one element and a pseudo-element.
        let rules = format!("p::before{{content:'a'}}{selector}{{content:'b'}}");
        let expected = if wins { "b" } else { "a" };
        // A bare pseudo-element also marks the ancestors, which come first.
        assert!(made(&rules, body).ends_with(expected), "{selector}");
    }
    // An element rule never reaches the box and its rule never leaks back.
    let scene = render("p{color:red}p::before{content:'a';color:blue}", body);
    assert_ne!(scene.items[0].paint, scene.items[1].paint);
}

#[test]
fn replaced_and_hidden_owners_generate_nothing() {
    let rules = "*::before{content:'g'}";
    for body in [
        "<img alt=z width=5 height=5>",
        "<input value=v>",
        "<p hidden>x</p>",
        "<p style='display:none'>x</p>",
    ] {
        let around = made(rules, "<div></div>").len();
        assert_eq!(
            made(rules, &format!("<div>{body}</div>")).len(),
            around,
            "{body}"
        );
    }
}

#[test]
fn generated_text_joins_a_link_without_naming_an_anchor_or_link() {
    let scene = render(
        "a::before{content:'<'}a::after{content:attr(href);display:block}",
        "<a id=k href=there>go</a>",
    );
    assert_eq!(scene.links, ["there"]);
    assert_eq!(scene.anchors.keys().collect::<Vec<_>>(), ["k"]);
    let runs: Vec<_> = scene.runs.iter().map(|r| (&*r.text, r.link)).collect();
    assert_eq!(runs, [("<", Some(0)), ("go", Some(0)), ("there", Some(0))]);
    // The ornament takes a click like the rest of its link.
    assert_eq!(scene.hit_test(5., 10.), Some(0));
}

#[test]
fn an_edited_document_drops_boxes_computed_for_the_earlier_tree() {
    let html = "<style>b::before{content:'g'}</style><p><b>x</b></p>";
    let mut doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let measure = |s: &str, _| s.len() as f64;
    let texts = |doc: &_, styles: &_| {
        let scene = styled::layout(doc, styles, 100., &measure);
        let runs = scene.runs.into_iter();
        runs.map(|r| r.text).collect::<Vec<_>>()
    };
    assert_eq!(texts(&doc, &styles), ["g", "x"]);
    doc.create_element("i").unwrap();
    assert_eq!(texts(&doc, &styles), ["x"]);
    let current = css::compute(&doc, &|_| None);
    assert_eq!(texts(&doc, &current), ["g", "x"]);
}

#[test]
fn box_and_text_limits_omit_later_boxes_only() {
    let count = |rules: &str, n: usize| {
        let body = "<b></b>".repeat(n);
        let runs = texts(rules, &body);
        runs.iter().map(|r| r.0.matches('g').count()).sum::<usize>()
    };
    let one = "b::before{content:'g';display:block}";
    assert_eq!(count(one, 8191), 8191);
    assert_eq!(count(one, 8192), 8192);
    assert_eq!(count(one, 8193), 8192);
    // 256 KiB of generated text holds exactly 64 copies of 4,096 bytes.
    let long = format!("b::before{{content:'g{}';display:block}}", "a".repeat(4095));
    assert_eq!(count(&long, 64), 64);
    assert_eq!(count(&long, 65), 64);
}

#[test]
fn a_clearing_block_starts_below_every_float() {
    let float = "<i style='float:left;width:30px;height:50px'></i>";
    let page = |style: &str| {
        let scene = render("", &format!("{float}<p style='margin:0;{style}'>x</p>"));
        (scene.runs[0].x, scene.runs[0].y)
    };
    assert_eq!(page(""), (30., 0.));
    assert_eq!(page("clear:none"), (30., 0.));
    assert_eq!(page("clear:both"), (0., 50.));
    // One-sided clearing stays unsupported, as does a second keyword.
    assert_eq!(page("clear:both;clear:left"), (0., 50.));
    assert_eq!(page("clear:both none"), (30., 0.));
}

#[test]
fn ordinary_pages_carry_no_mark() {
    let page = "<p style='letter-spacing:1px'>a</p>";
    let scene = render("", page);
    assert!(!format!("{scene:?}").contains("generated"));
    assert!(unmarked(scene).runs[0].effect.is_some());
}
