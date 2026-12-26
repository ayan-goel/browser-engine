use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

fn text(scene: &Scene) -> Vec<&str> {
    scene.runs.iter().map(|run| run.text.as_str()).collect()
}

#[test]
fn counters_follow_generated_items_and_resume_after_nested_lists() {
    let scene = render(
        "<style>li,.item{display:list-item} .flat{display:contents}</style>\
         <ol start=9><li>A</li><li hidden>B</li><li style='display:block'>C</li>\
         <li style='list-style-type:none'>D</li><li>E<ul><li>F</li></ul>\
         <ol><li>G</li></ol></li><li value=-2>H</li>\
         <div class=flat><div class=item>I</div></div><li>J</li></ol>",
        320.,
    );
    assert_eq!(
        text(&scene),
        [
            "9.", "A", "C", "D", "11.", "E", "◦", "F", "1.", "G", "-2.", "H", "-1.", "I", "0.", "J"
        ]
    );
}

#[test]
fn marker_uses_its_own_font_color_and_link_even_with_a_tall_first_child() {
    let scene = render(
        "<body style='margin:0;line-height:20px'>\
         <a href=outer style='display:list-item;color:red;margin-left:40px;padding:5px'>\
         <span style='font-size:24px;line-height:36px;color:blue'>A</span></a>\
         <div style='display:list-item;margin-left:40px'><a href=inner>B</a></div>",
        320.,
    );
    assert_eq!(text(&scene), ["•", "A", "•", "B"]);
    let marker = &scene.runs[0];
    // The marker sits on the baseline that the larger text shares.
    let rise = (24. - 16.) * (1825. - 443.) / 4096.;
    assert_eq!(
        (marker.x, marker.y, marker.font.size),
        (22., 13. + rise, 16.)
    );
    assert_eq!(scene.hit_test(22., 16.), Some(0));
    assert_eq!(scene.hit_test(32., 16.), None);
    assert_eq!(scene.hit_test(45., 5.), Some(0));
    assert_eq!(scene.hit_test(22., 46.), None);
    assert_eq!(scene.hit_test(40., 46.), Some(1));
    assert!(scene.items.iter().any(|item| item.paint
        == Paint::Text {
            run: 0,
            color: Some(0xff0000ff),
            underline: false
        }));
}

#[test]
fn empty_items_reserve_a_line_without_stealing_space_from_descendants() {
    let scene = render(
        "<style>body{margin:0;line-height:20px} div{display:list-item;margin-left:40px}</style>\
         <div></div><div style='list-style-type:none'></div><div>   </div>\
         <div><section>X</section></div><div style='height:4px'></div>Y",
        320.,
    );
    assert_eq!(text(&scene), ["•", "•", "•", "X", "•", "Y"]);
    assert_eq!(
        scene.runs.iter().map(|r| r.y).collect::<Vec<_>>(),
        [0., 20., 40., 40., 60., 64.]
    );
}

#[test]
fn block_flow_spellings_match_wrapping_hits_anchors_and_marker_pixels() {
    let aliases = [
        "block list-item",
        "list-item block",
        "flow list-item",
        "list-item flow",
        "flow block list-item",
        "block flow list-item",
        "flow list-item block",
        "block list-item flow",
        "list-item block flow",
        "list-item flow block",
    ];
    for width in [320, 1024] {
        let draw = |display: &str| {
            let page = format!(
                "<body style='margin:0;line-height:20px'>Before\
                <a id=x href=next style='display:none;display:{display};margin-left:48px;\
                width:25%;color:red'>abcdef ghijkl</a>After"
            );
            let scene = render(&page, width as f64);
            let view = View {
                width,
                height: 80,
                scroll: 0.,
                scale: 1.,
                focus: None,
            };
            let images = Images::default();
            let mut painter = Painter::new().unwrap();
            let rgba = painter.render(&scene, &images, view).unwrap();
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view, || true)
                    .unwrap_err(),
                PaintError::Cancelled
            );
            (scene, rgba)
        };
        let (scene, frame) = draw("list-item");
        assert_eq!(scene.anchors["x"], 20.);
        assert_eq!(scene.height, if width == 320 { 80. } else { 60. });
        assert_eq!(scene.runs[1].text, "•");
        assert_eq!(scene.hit_test(30., 20.), Some(0));
        assert_eq!(scene.hit_test(40., 20.), None);
        assert_eq!(scene.hit_test(48., 20.), Some(0));
        if width == 320 {
            assert_eq!((scene.runs[3].x, scene.runs[3].y), (48., 40.));
            assert_eq!(scene.hit_test(48., 40.), Some(0));
        }
        // Only the marker occupies the gutter of the first line.
        assert!((20..40).any(|y| (30..40).any(|x| {
            let offset = 4 * (y * width + x);
            frame[offset] == 255 && frame[offset + 1] < 200
        })));
        for alias in aliases {
            let (other, pixels) = draw(alias);
            assert_eq!(other, scene, "{alias}");
            assert!(pixels == frame, "{alias}");
        }
    }
}

#[test]
fn implicit_scope_ends_after_siblings_even_when_the_next_branch_is_deeper() {
    let scene = render(
        "<style>div{display:list-item;list-style-type:decimal}</style>\
        <section><div>A</div><div>B</div></section>\
        <section><article><main><div>C</div></main></article></section>",
        320.,
    );
    assert_eq!(text(&scene), ["1.", "A", "2.", "B", "1.", "C"]);
}

#[test]
fn invalid_ordinals_fall_back_and_valid_extremes_do_not_wrap() {
    let scene = render(
        "<style>li{display:list-item}</style>\
        <ol start=2147483647><li></li><li value=2147483648></li>\
        <li value=-2147483648></li><li value=-2147483649></li></ol>\
        <ol start=2147483648><li></li></ol>",
        320.,
    );
    assert_eq!(
        text(&scene),
        [
            "2147483647.",
            "2147483648.",
            "-2147483648.",
            "-2147483647.",
            "1."
        ]
    );
}

#[test]
fn images_keep_their_own_marker_and_link_when_pixels_arrive() {
    let page = b"<body style='margin:0;line-height:20px'><ol style='margin:0'>\
        <a href=next><img id=x style='display:list-item' width=40 height=24 alt=alt></a></ol>";
    let doc = parse([page.as_slice()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for loaded in [false, true] {
        let scene = with_images(&doc, &styles, 320., &|s, _| s.len() as f64 * 10., &|_| {
            loaded.then_some(Picture {
                index: 0,
                width: 40,
                height: 24,
            })
        });
        assert_eq!(scene.height, 24.);
        assert_eq!(scene.anchors["x"], 0.);
        assert_eq!(scene.runs[0].text, "1.");
        assert_eq!(scene.hit_test(12., 0.), Some(0));
        assert_eq!(scene.hit_test(32., 0.), None);
        assert_eq!(scene.hit_test(40., 0.), Some(0));
        assert_eq!(scene.runs.len(), if loaded { 1 } else { 2 });
    }
}
