use super::*;
use crate::html::parse;

// Room under the baseline of a 16 px line that is 20 px high, where any
// picture leaves space for the descenders of its text.
const BELOW: f64 = 4.6015625;

fn render(source: &str, width: f64) -> Scene {
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    // Fixed advances isolate box positions and wrap decisions from font files.
    layout(&doc, &styles, width, &|text, _| {
        text.chars().count() as f64 * 10.
    })
}

#[test]
fn content_box_and_sibling_collapse_at_reference_widths() {
    let source = r#"<style>
    body {margin:0} main {width:50%;margin:0 auto;padding:10px;border:2px solid #123456;background-color:#fff}
    p {margin:10px 0 20px; line-height:20px} .two {margin-top:12px}
    </style><main><p>one</p><p class=two>two</p></main>"#;
    for width in [320., 1024.] {
        let scene = render(source, width);
        assert_eq!(scene.runs.len(), 2);
        assert_eq!(scene.runs[0].x, width * 0.25);
        assert_eq!(scene.runs[0].y, 22.);
        assert_eq!(scene.runs[1].y, 62.);
        assert_eq!(scene.height, 114.);
        assert_eq!(
            scene.items[0].bounds,
            Rect {
                x: width * 0.25 - 12.,
                y: 0.,
                width: width / 2. + 24.,
                height: 114.
            }
        );
        assert_eq!(scene.items[1].paint, Paint::Fill { color: 0x123456ff });
        assert_eq!(scene.items[1].bounds.height, 2.);
    }
}

#[test]
fn negative_margins_fixed_height_and_hidden_subtrees() {
    let scene = render(
        "<body style='margin:0'><div style='height:50px;margin-bottom:-5px'></div><div style='margin-top:8px'><a href='x' style='display:none'>skip</a>visible</div>",
        320.,
    );
    assert_eq!(scene.runs[0].y, 53.);
    assert_eq!(scene.runs[0].text, "visible");
    assert!(scene.links.is_empty());
}

#[test]
fn soft_breaks_preserve_unbreakable_words_and_partial_link_targets() {
    let scene = render(
        "<main style='width:75px;line-height:24px'>1 <a href='a'>two thre<b>e</b> six</a> lastword</main>",
        320.,
    );
    assert_eq!(scene.links, ["a"]);
    let links: Vec<_> = scene.runs.iter().filter(|r| r.link == Some(0)).collect();
    assert_eq!(
        links.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(),
        ["two", "thre", "e", "six"]
    );
    assert_eq!(links[1].y, links[2].y);
    assert_eq!(links[3].y - links[1].y, 24.);
    for run in links {
        assert_eq!(scene.hit_test(run.x + 1., run.y + 1.), Some(0));
    }
    assert_eq!(scene.hit_test(80., 9.), None);
    assert_eq!(scene.runs.last().unwrap().width, 80.);
}

#[test]
fn preformatted_text_and_breaks_leave_blank_lines() {
    let scene = render(
        "<div style='white-space:pre;line-height:25px'> a  b\n\nc<br>d</div>",
        320.,
    );
    assert_eq!(scene.runs[0].text, " a  b");
    assert_eq!(scene.runs[2].y - scene.runs[0].y, 75.);
}

#[test]
fn measure_the_joined_text_before_committing_a_line() {
    let doc = parse([b"<div style='width:30px'>a b</div>".as_slice()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let scene = layout(&doc, &styles, 320., &|text, _| {
        if text == "a b" { 31. } else { 10. }
    });
    assert_eq!(scene.runs.len(), 2);
}

#[test]
fn empty_link_does_not_create_a_dead_keyboard_target() {
    let scene = render("<a href='empty'> </a><a href='visible'>ok</a>", 320.);
    assert_eq!(scene.links, ["visible"]);
    assert_eq!(scene.link_bounds(0), Some(scene.runs[0].bounds()));
}

#[test]
fn image_arrival_reflows_alt_text_and_preserves_link_geometry() {
    let doc=parse([b"<body style='margin:0'><a href='next'><img src='x' alt='none' width='90' style='width:50%'></a><img src='x' height='20'><img src='x'>".as_slice()],None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let measure = |text: &str, _: Font| text.len() as f64 * 10.;
    let missing = layout(&doc, &styles, 320., &measure);
    assert_eq!(missing.runs[0].text, "none");
    let image = Picture {
        index: 0,
        width: 120,
        height: 60,
    };
    for width in [320., 1024.] {
        let scene = with_images(&doc, &styles, width, &measure, &|_| Some(image));
        assert!(scene.runs.is_empty());
        let rect = scene.link_bounds(0).unwrap();
        assert_eq!((rect.width, rect.height), (width / 2., width / 4.));
        assert_eq!(scene.hit_test(1., 1.), Some(0));
        assert_eq!(scene.hit_test(rect.width, 1.), None);
        assert_eq!(scene.items[1].bounds.width, 40.);
        assert_eq!(scene.items[2].bounds.width, 120.);
    }
}

mod fragments;

#[test]
fn cpu_replay_keeps_nested_fills_below_their_contents() {
    use crate::paint::{Painter, View};
    let source = "<body style='margin:0;line-height:24px'>\
        <span style='padding:0 4px;border:2px solid red;background-color:blue'>\
        <b style='padding:0 4px;background-color:white'>I</b></span>";
    let mut painter = Painter::new().unwrap();
    for width in [320, 1024] {
        let scene = render(source, width as f64);
        let view = View {
            width,
            height: 24,
            scale: 1.,
            scroll: 0.,
            focus: None,
        };
        let frame = painter
            .render(&scene, &crate::image::Images::default(), view)
            .unwrap();
        let pixel = |x: usize, y: usize| &frame[4 * (y * width + x)..][..4];
        assert_eq!(pixel(0, 12), [255, 0, 0, 255]);
        assert_eq!(pixel(2, 12), [0, 0, 255, 255]);
        assert_eq!(pixel(6, 12), [255; 4]);
        assert!((0..24).any(|y| (10..20).any(|x| pixel(x, y)[0] < 128)));
    }
}

mod break_spaces;
mod calculations;
mod combined;
mod display_contents;
mod display_flow;
mod floats;
mod flow_root;
mod inline_list;
mod list_flow;
mod nowrap;
mod pending;
mod pre_line;
mod pre_wrap;
mod ruby;
mod run_in;
mod space_replay;
mod space_trim;
mod table;

#[test]
fn white_space_aliases_match_line_breaks_and_pixels() {
    use crate::image::Images;
    use crate::paint::{Painter, View};
    for width in [70, 320] {
        let draw = |value: &str| {
            let source = format!(
                "<body style='margin:0;line-height:20px;white-space:{value}'><a href=next>AB   CD\nEF GH</a>"
            );
            let scene = render(&source, width as f64);
            let view = View {
                width,
                height: 80,
                scale: 1.,
                scroll: 0.,
                focus: None,
            };
            let pixels = Painter::new()
                .unwrap()
                .render(&scene, &Images::default(), view)
                .unwrap();
            (scene, pixels)
        };
        let normal = draw("normal");
        let pre = draw("pre");
        let nowrap = draw("nowrap");
        assert_eq!(nowrap.0.height, 20.);
        assert_eq!(nowrap.0.runs[0].text, "AB CD EF GH");
        if width == 320 {
            assert!(nowrap == normal);
        } else {
            assert!(nowrap.1 != normal.1);
        }
        for alias in ["collapse nowrap", "nowrap collapse"] {
            assert!(
                draw(&format!("pre;white-space:{alias}")) == nowrap,
                "{alias}"
            );
        }
        // Fixed 10 px advances force a soft wrap only in the narrow view.
        // A preserved newline must still break the wide view.
        assert_eq!(normal.0.height, if width == 70 { 40. } else { 20. });
        assert_eq!(pre.0.height, 40.);
        assert!(normal.1 != pre.1);
        for alias in ["collapse", "wrap", "wrap collapse", "collapse wrap"] {
            assert!(
                draw(&format!("pre;white-space:{alias}")) == normal,
                "{alias}"
            );
        }
        for alias in ["preserve nowrap", "nowrap preserve"] {
            assert!(
                draw(&format!("normal;white-space:{alias}")) == pre,
                "{alias}"
            );
        }
    }
}
mod atomic;
mod flex;
mod grid;
mod position;
mod position_contexts;
mod scene_storage;
