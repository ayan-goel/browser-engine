use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

const STYLE: &str = "<style>body{margin:0;line-height:20px}g{display:table}r{display:table-row}c{display:table-cell}</style>";

fn positions(scene: &Scene) -> Vec<(&str, f64, f64)> {
    scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect()
}

#[test]
fn shared_tracks_shrink_wrap_and_overflow_at_word_minima() {
    let page = format!("{STYLE}<g><r><c>AB CD</c><c>X</c></r><r><c>A</c><c>YZ</c></r></g>end");
    for (width, x) in [(40., 20.), (55., 35.), (25., 20.)] {
        let scene = render(&page, width);
        assert_eq!(
            positions(&scene),
            [
                ("AB", 0., 0.),
                ("CD", 0., 20.),
                ("X", x, 0.),
                ("A", 0., 40.),
                ("YZ", x, 40.),
                ("end", 0., 60.)
            ]
        );
    }
    assert_eq!(
        positions(&render(&page, 320.)),
        [
            ("AB CD", 0., 0.),
            ("X", 50., 0.),
            ("A", 0., 20.),
            ("YZ", 50., 20.),
            ("end", 0., 40.)
        ]
    );
}

#[test]
fn group_order_tracks_source_links_and_first_id_before_paint() {
    let page = format!(
        "{STYLE}<g style='background:blue'>\
        <f style='display:table-footer-group' id=dup><a href=end>foot</a></f>\
        <b style='display:table-row-group;background:red'><r id=row><c>A</c><c>B</c></r></b>\
        <h style='display:table-header-group' id=dup><a href=start>head</a></h>\
        <h style='display:table-header-group'>last</h></g>"
    );
    let scene = render(&page, 320.);
    assert_eq!(
        positions(&scene),
        [
            ("head", 0., 0.),
            ("A", 0., 20.),
            ("B", 40., 20.),
            ("last", 0., 40.),
            ("foot", 0., 60.)
        ]
    );
    assert_eq!(scene.links, ["end", "start"]);
    assert_eq!(scene.anchors["dup"], 60.);
    assert_eq!(scene.anchors["row"], 20.);
    assert_eq!(scene.hit_test(1., 1.), Some(1));
    assert_eq!(scene.hit_test(1., 61.), Some(0));
    assert_eq!(scene.items[0].bounds.height, 80.);
    assert!(
        scene
            .items
            .iter()
            .any(|i| i.paint == Paint::Fill { color: 0xff0000ff }
                && i.bounds.width == 50.
                && i.bounds.y == 20.)
    );
}

#[test]
fn missing_boxes_match_explicit_grid_in_scenes_pixels_and_hits() {
    let draw = |width: usize, content: &str| {
        let scene = render(
            &format!(
                "{STYLE}<style>a{{display:table-cell;background:red;padding:2px;border:1px solid blue}}r{{height:32px}}</style>{content}after"
            ),
            width as f64,
        );
        let view = View {
            width,
            height: 90,
            scroll: 0.,
            scale: 1.,
            focus: None,
        };
        let mut painter = Painter::new().unwrap();
        let images = Images::default();
        let pixels = painter.render(&scene, &images, view).unwrap();
        assert_eq!(
            painter
                .render_with_cancel(&scene, &images, view, || true)
                .unwrap_err(),
            PaintError::Cancelled
        );
        assert_eq!(painter.render(&scene, &images, view).unwrap(), pixels);
        (scene, pixels)
    };
    for width in [320, 1024] {
        let expected = draw(
            width,
            "<g><r><a href=x id=link>A</a><c>BB</c></r><r><c>CCC</c></r></g>",
        );
        let scene = &expected.0;
        assert_eq!(scene.height, 84.);
        assert_eq!(scene.hit_test(29., 31.), Some(0));
        assert_eq!(scene.hit_test(30., 31.), None);
        assert_eq!(scene.hit_test(1., 32.), None);
        assert_eq!(&expected.1[4 * (width * 30 + 28)..][..4], [255, 0, 0, 255]);
        for body in [
            "<r><a href=x id=link>A</a> \n<c>BB</c></r> <r>CCC</r>",
            "<g><r><span style='display:contents'><a href=x id=link>A</a></span> <c hidden>hidden</c>BB</r><r>CCC</r></g>",
        ] {
            let (actual, pixels) = draw(width, body);
            assert_eq!(actual, *scene);
            assert!(pixels == expected.1);
        }
        for role in ["table", "table block", "BlOcK/**/TaBlE", r"t\61 ble"] {
            let body = format!(
                "<div style='display:none;display:{role}'><r><a href=x id=link>A</a><c>BB</c></r><r>CCC</r></div>"
            );
            let (actual, pixels) = draw(width, &body);
            assert_eq!(actual, *scene);
            assert!(pixels == expected.1);
        }
    }
}

#[test]
fn anonymous_table_wraps_adjacent_cells_and_stops_at_content() {
    let scene = render(
        &format!(
            "{STYLE}<c>one</c> <!-- gap --><span style='display:contents'><c>two</c></span>text<c>three</c>"
        ),
        320.,
    );
    assert_eq!(
        positions(&scene),
        [
            ("one", 0., 0.),
            ("two", 30., 0.),
            ("text", 0., 20.),
            ("three", 0., 40.)
        ]
    );
}

#[test]
fn image_arrival_suppression_and_depth() {
    let html = format!(
        "{STYLE}<style>c{{vertical-align:top}}</style>{}<r><c><a href=pic><img alt=A></a></c><c>B</c></r><r><c>C</c><c>D</c></r>{}",
        "<g>".repeat(200),
        "</g>".repeat(200)
    );
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let draw = |image| {
        with_images(&doc, &styles, 320., &|s, _| s.len() as f64 * 10., &|_| {
            image
        })
    };
    assert_eq!(
        positions(&draw(None)),
        [
            ("A", 0., 0.),
            ("B", 10., 0.),
            ("C", 0., 20.),
            ("D", 10., 20.)
        ]
    );
    let scene = draw(Some(Picture {
        index: 0,
        width: 40,
        height: 24,
    }));
    assert_eq!(
        positions(&scene),
        [("B", 40., 0.), ("C", 0., 24.), ("D", 40., 24.)]
    );
    assert_eq!(scene.hit_test(39., 23.), Some(0));
    assert_eq!(scene.height, 44.);
}

#[test]
fn descendants_contribute_both_edges_and_table_height_is_a_minimum() {
    let page = format!(
        "{STYLE}<g style='margin:3px auto;height:60px'>\
       <c><div style='padding:0 4px 0 2px'>XY</div></c><c>Z</c></g>after"
    );
    let scene = render(&page, 320.);
    assert_eq!(
        positions(&scene),
        [("XY", 144., 3.), ("Z", 168., 3.), ("after", 0., 66.)]
    );
    let page = format!(
        "{STYLE}<g style='width:50%;height:5px'>\
        <c style='white-space:nowrap'>A B</c><c style='height:30px'>Z</c></g>after"
    );
    for width in [80., 320., 1024.] {
        let scene = render(&page, width);
        // Surplus follows the content, 30 to 10.
        let second = 30. + (width * 0.5 - 40.) * 0.75;
        assert_eq!(
            positions(&scene),
            [("A B", 0., 0.), ("Z", second, 0.), ("after", 0., 30.)]
        );
    }
}

mod roles;
