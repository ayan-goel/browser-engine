use super::*;
use crate::{
    image::Images,
    paint::{PaintError, Painter, View},
};

fn text(scene: &Scene) -> Vec<&str> {
    scene.runs.iter().map(|r| r.text.as_str()).collect()
}

#[test]
fn inline_list_markers_follow_visible_boxes_and_share_block_ordinals() {
    let scene = render(
        "<style>li,span{display:inline list-item} .block{display:flow-root list-item}</style>\
        <ol start=9><li>A</li><li hidden>skip</li><li style='list-style-type:none'>B</li>\
        <li class=block>C<ul><li>D</li></ul></li><li value=-3>E</li>\
        <div style='display:contents'><span>F</span></div><li value=bad>G</li>\
        <li style='display:list-item'>H</li></ol>",
        320.,
    );
    assert_eq!(
        text(&scene),
        [
            "9. ", "AB", "11.", "C", "◦ ", "D", "-3. ", "E", "-2. ", "F", "-1. ", "G", "0.", "H"
        ]
    );
}

#[test]
fn inside_marker_moves_with_the_first_word_and_opens_only_once() {
    let page = "<body style='margin:0;line-height:20px'>ABC \
        <a id=item href=next style='display:inline list-item;padding:0 3px;background:blue;\
        list-style-type:decimal;color:red'>ab cd</a>";
    // Prefix plus separator costs 40 px. The first fragment needs another
    // 53 px including opening padding, the decimal suffix and two letters.
    let narrow = render(page, 92.);
    assert_eq!(text(&narrow), ["ABC", "1. ", "ab cd"]);
    assert_eq!(narrow.anchors["item"], 20.);
    assert_eq!((narrow.runs[1].x, narrow.runs[1].width), (3., 30.));
    assert_eq!(narrow.hit_test(32., 21.), Some(0));
    assert_eq!(narrow.hit_test(85., 21.), Some(0));
    assert_eq!(narrow.hit_test(86., 21.), None);
    let exact = render(page, 93.);
    assert_eq!(text(&exact), ["ABC ", "1. ", "ab", "cd"]);
    assert_eq!(exact.anchors["item"], 0.);
    assert_eq!(exact.height, 40.);
    assert_eq!(exact.hit_test(39., 0.), None);
    assert_eq!(exact.hit_test(40., 0.), Some(0));
    assert_eq!(exact.hit_test(92., 0.), Some(0));
    assert_eq!(exact.hit_test(22., 20.), Some(0));
    assert_eq!(exact.hit_test(23., 20.), None);
}

#[test]
fn empty_marker_link_owns_its_suffix_and_focus_even_without_text() {
    let page = "<body style='margin:0;line-height:20px'>\
        <a href=empty style='display:inline list-item;list-style-type:none'></a>\
        <a href=first style='display:inline list-item;color:red'></a>\
        <span style='display:inline list-item'><a href=second>X</a></span>";
    let scene = render(page, 320.);
    assert_eq!(scene.links, ["first", "second"]);
    assert_eq!(text(&scene), ["• ", "• ", "X"]);
    assert_eq!(scene.hit_test(19., 0.), Some(0));
    assert_eq!(scene.hit_test(20., 0.), None);
    assert_eq!(scene.hit_test(40., 0.), Some(1));
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let mut view = View {
        width: 320,
        height: 40,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let plain = painter.render(&scene, &images, view).unwrap();
    view.focus = Some(0);
    let focused = painter.render(&scene, &images, view).unwrap();
    assert!(
        plain
            .chunks_exact(4)
            .take(20 * 320)
            .enumerate()
            .any(|(i, p)| i % 320 < 20 && p[0] == 255 && p[1] < 200)
    );
    for (i, (a, b)) in plain
        .chunks_exact(4)
        .zip(focused.chunks_exact(4))
        .enumerate()
    {
        if i % 320 >= 20 || i / 320 >= 20 {
            assert_eq!(a, b);
        }
    }
    assert_ne!(plain[19 * 4], focused[19 * 4]);
    assert_eq!(
        painter
            .render_with_cancel(&scene, &images, view, || true)
            .unwrap_err(),
        PaintError::Cancelled
    );
    assert!(painter.render(&scene, &images, view).unwrap() == focused);
}

#[test]
fn inline_list_image_keeps_label_and_reserved_box_together() {
    let page = b"<body style='margin:0;line-height:20px'>XX<a href=x>\
        <img style='display:inline list-item' width=30 height=20 id=pic alt=abc></a>Z";
    let doc = parse([page.as_slice()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for loaded in [false, true] {
        let scene = with_images(
            &doc,
            &styles,
            60.,
            &|s, _| s.chars().count() as f64 * 10.,
            &|_| {
                loaded.then_some(Picture {
                    index: 0,
                    width: 30,
                    height: 20,
                })
            },
        );
        assert_eq!(scene.anchors["pic"], 20.);
        assert_eq!(scene.runs[1].text, "• ");
        assert_eq!((scene.runs[1].x, scene.runs[1].y), (0., 20. + BELOW));
        assert_eq!(scene.hit_test(0., 20. + BELOW), Some(0));
        assert_eq!(scene.hit_test(49., 20.), Some(0));
        assert_eq!(scene.hit_test(50., 20.), None);
        assert_eq!(scene.runs.last().unwrap().x, 50.);
    }
}

#[test]
fn marker_font_and_height_belong_to_the_item_across_breaks() {
    let page = "<body style='margin:0;line-height:20px'>\
        <span style='display:inline list-item;font-size:24px;color:red;white-space:nowrap'>\
        <b style='line-height:40px;color:blue'>A B</b><br>C</span>D";
    let scene = render(page, 30.);
    assert_eq!(text(&scene), ["• ", "A B", "C", "D"]);
    let marker = &scene.runs[0];
    // The larger text shares the baseline of its 16 px block, which moves it
    // and its line up by the difference between the two fonts.
    let rise = (24. - 16.) * (1825. - 443.) / 4096.;
    assert_eq!((marker.y, marker.font.size), (10., 24.));
    assert!(scene.items.iter().any(|item| item.paint
        == Paint::Text {
            run: 0,
            color: Some(0xff0000ff),
            underline: false
        }));
    assert_eq!(scene.height, 60. + rise);
}

#[test]
fn trim_stops_at_visible_markers_in_either_direction() {
    for (markup, expected) in [
        (
            "A<i style='white-space:discard-after'></i><span></span> B",
            vec!["A", "• ", " B"],
        ),
        (
            "A <span></span><i style='white-space:discard-before'></i>B",
            vec!["A ", "• ", "B"],
        ),
        (
            "A <span style='list-style-type:none'></span><i style='white-space:discard-before'></i>B",
            vec!["AB"],
        ),
    ] {
        let page = format!("<style>span{{display:inline list-item}}</style>{markup}");
        assert_eq!(text(&render(&page, 320.)), expected);
    }
}
