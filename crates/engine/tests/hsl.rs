use engine::{
    css::{self, Computed, Length},
    html::{self, NodeKind},
    image::Images,
    paint::{PaintError, Painter, View},
    styled,
};
use std::collections::HashSet;

const LITERALS: [(&str, u32); 24] = [
    ("hsl(0,100%,50%)", 0xff0000ff),
    ("hsla(60 100% 50%)", 0xffff00ff),
    ("hsl(120deg 100% 50% / 50%)", 0x00ff0080),
    ("hsla(200grad,100%,50%,.25)", 0x00ffff40),
    ("HSL(-120DEG, 100%, 50%, 0)", 0x0000ff00),
    ("hSlA(660 100% 50%/1)", 0xff00ffff),
    ("hsl(+30 100 50)", 0xff8000ff),
    ("hsl(.25TuRn 100% 50)", 0x80ff00ff),
    ("hsl(-.5turn 100 50% / 30%)", 0x00ffff4d),
    ("hsl(3.141592653589793rad 100% 50%)", 0x00ffffff),
    ("hsl(-100GRAD,100%,50%)", 0x8000ffff),
    ("hsl(2.1e2 50% 40%)", 0x336699ff),
    ("hsla(330,50%,60%,75%)", 0xcc6699bf),
    ("hsl(42 0% 10%)", 0x1a1a1aff),
    ("hsl(12 -20% 90% / 2)", 0xe6e6e6ff),
    ("hsl(180 150% 20% / -10%)", 0x00666600),
    ("hsl(50 20% -1%)", 0x000000ff),
    ("hsl(90 100% 150% / 101%)", 0xffffffff),
    ("hsl(1e308turn 100% 50%)", 0xff0000ff),
    ("hsl(360 100% 25%/.49999)", 0x8000007f),
    ("hsl(0 100% 75%/.5)", 0xff808080),
    ("hsla(15 80% 50% / .1)", 0xe64d1a1a),
    (r"h\73 l(180, 50%, 40%, 40%)", 0x33999966),
    ("hsl(/**/120\t/**/ 50%\n40%/**//.8)", 0x339933cc),
];

const VARIABLES: [(&str, u32); 8] = [
    ("hsl(var(--h) 50% 40%)", 0x336699ff),
    ("hsla(var(--tone)/var(--opacity))", 0x33669980),
    ("hsl(var(--missing, 0,100%,50%), .2)", 0xff000033),
    ("var(--swatch)", 0x00ff00ff),
    ("var(--missing, hsla(.5turn 80% 50%))", 0x1ae6e6ff),
    ("hsl(var(--cycle, 60) 100% 50%)", 0xffff00ff),
    ("hsl(0 var(--sat) 50%/var(--absent,.4))", 0xbf404066),
    ("hsla(var(--legacy),var(--opacity))", 0x0000ff80),
];

const REJECTED: [&str; 16] = [
    "hsl(30,100%,50%/.5)",
    "hsl(30 100% 50%,.5)",
    "hsla(30, 100 50%)",
    "hsl(30,100,50%)",
    "hsl(30,100%,50)",
    "hsl(30% 100% 50%)",
    "hsl(30px 100% 50%)",
    "hsl(30/**/100% 50%)",
    "hsl(30 100% 50%/)",
    "hsl(30 100% 50%/.5 .5)",
    "hsla(30,100%,50%,3deg)",
    "hsl(1e999turn 100% 50%)",
    "hsl(none 50% 50%)",
    "hsl(from red h s l)",
    "hsl(calc(10 + 20) 50% 50%)",
    "hsl(30 100% 50%/calc(.5))",
];

fn probe(css: &str) -> Computed {
    let page = format!(
        "<style>:root{{--h:210deg;--tone:var(--h) 50% 40%;--legacy:240,100%,50%;\
         --opacity:50%;--sat:50%;--swatch:hsl(120 100% 50%);--cycle:var(--cycle)}}\
         body{{color:#abcdef}}</style><p style='color:#123456;{css};width:73px'>"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    css::compute(&doc, &|_| panic!("unexpected sheet"))
        .into_iter()
        .find(|(id, _)| {
            matches!(&doc.get(*id).unwrap().kind, NodeKind::Element { name, .. } if name == "p")
        })
        .unwrap()
        .1
}

#[test]
fn local_hsl_matrix() {
    let mut seen = HashSet::new();
    let mut failures = Vec::new();
    for (value, expected) in LITERALS
        .into_iter()
        .chain(VARIABLES)
        .chain(REJECTED.map(|v| (v, 0x123456ff)))
    {
        assert!(seen.insert(value), "duplicate {value}");
        let p = probe(&format!("color:{value}!important;background:currentcolor"));
        if p.color != expected || p.background != expected || p.width() != Length::Px(73.) {
            failures.push((value, expected, p.color, p.background, p.width()));
        }
    }
    assert_eq!(seen.len(), 48);
    println!(
        "Local HSL selected=48 passed={} failed={} skipped=0",
        48 - failures.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{failures:x?}");
}

#[test]
fn invalid_substitution_unsets_the_winner_and_the_whole_border() {
    for args in [
        "var(--h)deg 50% 40%",
        "0 var(--sat)% 50%",
        "0 50% var(--h,30%)",
    ] {
        let p = probe(&format!(
            "color:hsl({args});background:red;background-color:hsl({args});\
            border:2px solid red;border:3px solid hsla({args})"
        ));
        assert_eq!(p.color, 0xabcdefff);
        assert_eq!(p.background, 0);
        assert_eq!(p.border_color, p.color);
        assert_eq!(p.border_width.top, 0.);
    }
}

#[test]
fn transparent_and_translucent_links_keep_their_hits_after_cancel() {
    let page = b"<style>body{margin:0;background:hsl(240 100% 50%);--a:50%}\
        a{display:block;width:4px;height:2px;color:hsl(0 100% 50%/var(--a));\
        background:currentcolor;border:1px solid hsla(120,100%,50%,1)}\
        #clear{--a:0;border-color:hsl(120 100% 50%/0)}</style>\
        <a href=save></a><a href=reset id=clear></a>";
    let doc = html::parse([page.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::layout(&doc, &styles, 8., &|_, _| panic!("unexpected text"));
    let view = View {
        width: 8,
        height: 8,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let images = Images::default();
    let mut painter = Painter::new().unwrap();
    assert_eq!(
        painter.render_with_cancel(&scene, &images, view, || true),
        Err(PaintError::Cancelled)
    );
    let frame = painter.render(&scene, &images, view).unwrap();
    assert_eq!(scene.links, ["save", "reset"]);
    assert_eq!(frame.len(), 8 * 8 * 4);
    for (i, pixel) in frame.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = (i % 8, i / 8);
        let expected = match (x, y) {
            (1..=4, 1..=2) => [128, 0, 127, 255],
            (0..=5, 0..=3) => [0, 255, 0, 255],
            _ => [0, 0, 255, 255],
        };
        assert_eq!(*pixel, expected, "{x}, {y}");
        assert_eq!(scene.hit_test(x as f64, y as f64), (x < 6).then_some(y / 4));
    }
}
