use super::*;
use crate::{
    image::Images,
    paint::{PaintError, Painter, View},
};

const STYLES: &str = "<style>body{margin:0;font-size:20px;line-height:20px}\
        ruby{display:ruby}rb{display:ruby-base}rt{display:ruby-text;font-size:10px}</style>";

fn positions(scene: &Scene) -> Vec<(&str, f64, f64)> {
    scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect()
}

#[test]
fn pairs_share_only_their_advance_and_extra_leading() {
    let page = format!(
        "{STYLES}Q<ruby id=both style='color:red'>\
        <rb id=base>AB</rb> <!--gap--><rt id=note style='line-height:80px'>x</rt>\
        <rb>C</rb><rt>xyz</rt></ruby>Z<br>tail"
    );
    let scene = render(&page, 320.);
    assert_eq!(
        positions(&scene),
        [
            ("Q", 0., 10.),
            ("AB", 10., 10.),
            ("x", 15., 0.),
            ("C", 40., 10.),
            ("xyz", 30., 0.),
            ("Z", 60., 10.),
            ("tail", 0., 30.)
        ]
    );
    assert_eq!(scene.height, 50.);
    assert_eq!(scene.anchors["both"], 10.);
    assert_eq!(scene.anchors["base"], 10.);
    assert_eq!(scene.anchors["note"], 0.);
    assert_eq!(scene.runs[2].height, 10.);
    assert_eq!(scene.runs[2].font.size, 10.);
    assert!(scene.items.iter().any(|i| i.paint
        == Paint::Text {
            run: 2,
            color: Some(0xff0000ff),
            underline: false
        }));
}

#[test]
fn anonymous_containers_links_and_source_order_survive_wrap() {
    let page = format!(
        "{STYLES}AA <rb><a href=one>B</a></rb><span hidden>hidden</span>\
        <a id=note href=two style='display:ruby-text;font-size:10px;padding:0 2px'>xxx</a>\
        <a href=three>C</a>"
    );
    // 30 px prefix, 34 px column and one adjacent 10 px letter.
    let scene = render(&page, 73.);
    assert_eq!(scene.links, ["one", "two", "three"]);
    assert_eq!(
        positions(&scene),
        [
            ("AA", 0., 0.),
            ("B", 12., 30.),
            ("xxx", 2., 20.),
            ("C", 34., 30.)
        ]
    );
    assert_eq!(scene.anchors["note"], 20.);
    for (x, y, link) in [
        (0., 20., Some(1)),
        (33., 29., Some(1)),
        (34., 29., None),
        (11., 30., None),
        (12., 30., Some(0)),
        (22., 30., None),
        (34., 30., Some(2)),
    ] {
        assert_eq!(scene.hit_test(x, y), link);
    }
    assert_eq!(render(&page, 74.).height, 30.);
}

#[test]
fn ordinary_spaces_allow_breaks_but_adjacent_latin_and_nowrap_do_not() {
    for (gap, mode, height) in [
        (" ", "normal", 60.),
        (" ", "nowrap", 30.),
        ("", "normal", 30.),
    ] {
        let page = format!(
            "{STYLES}<ruby style='white-space:{mode}'>\
        <rb>AB</rb><rt>x</rt>{gap}<rb>CD</rb><rt>yy</rt></ruby>"
        );
        assert_eq!(render(&page, 29.).height, height);
        assert_eq!(render(&page, 50.).height, 30.);
    }
}

#[test]
fn anonymous_base_hidden_annotation_and_plain_html_defaults() {
    let scene = render(&format!("{STYLES}<ruby>A<rt>xy</rt></ruby>"), 320.);
    assert_eq!(positions(&scene), [("A", 5., 10.), ("xy", 0., 0.)]);
    let scene = render(
        &format!(
            "{STYLES}<ruby><rb>AB</rb>\
        <a href=dead style='display:ruby-text;font-size:80px'>AB</a></ruby>"
        ),
        320.,
    );
    assert_eq!(positions(&scene), [("AB", 0., 0.)]);
    assert!(scene.links.is_empty());
    assert_eq!(scene.height, 20.);
    let plain = render("<ruby><rb>AB</rb><rt>xy</rt></ruby>", 320.);
    assert_eq!(plain.runs[0].text, "ABxy");
}

#[test]
fn block_and_run_in_boxes_keep_the_same_inner_columns() {
    let pair = "<rb><a href=first>A</a></rb><rt>x</rt>";
    for display in ["block ruby", "ruby block"] {
        let page = format!("{STYLES}Q<ruby style='display:{display};padding:2px'>{pair}</ruby>Z");
        let s = render(&page, 320.);
        assert_eq!(
            positions(&s),
            [
                ("Q", 0., 0.),
                ("A", 2., 32.),
                ("x", 2., 22.),
                ("Z", 0., 54.)
            ]
        );
    }
    for display in ["run-in ruby", "ruby run-in"] {
        let page = format!(
            "{STYLES}<ruby style='display:{display}'>{pair}</ruby>\
        <div style='padding-left:5px'><a href=second>Z</a></div>"
        );
        let s = render(&page, 320.);
        assert_eq!(
            positions(&s),
            [("A", 5., 10.), ("x", 5., 0.), ("Z", 15., 10.)]
        );
        assert_eq!(s.links, ["first", "second"]);
    }
}

#[test]
fn aliases_match_independent_stacked_lines_including_cancel_and_recovery() {
    for width in [320, 1024] {
        let draw = |page: &str| {
            let mut painter = Painter::new().unwrap();
            let images = Images::default();
            let scene = render(&format!("{STYLES}{page}"), width as f64);
            let view = View {
                width,
                height: 60,
                scale: 1.,
                scroll: 0.,
                focus: None,
            };
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view, || true)
                    .unwrap_err(),
                PaintError::Cancelled
            );
            painter.render(&scene, &images, view).unwrap()
        };
        let reference = draw("<div style='line-height:10px;font-size:10px;color:red'>xy</div>AB");
        for display in ["ruby", "inline ruby", "ruby inline"] {
            let actual = draw(&format!(
                "<ruby style='display:{display}'><rb>AB</rb><rt style='color:red'>xy</rt></ruby>"
            ));
            assert!(actual == reference, "{display} at {width}");
        }
    }
}

mod boundaries;
