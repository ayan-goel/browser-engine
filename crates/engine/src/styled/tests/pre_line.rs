use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

fn rows(contents: &str, width: f64) -> Scene {
    render(
        &format!("<body style='margin:0;line-height:20px;white-space:pre-line'>{contents}"),
        width,
    )
}

fn positions(scene: &Scene) -> Vec<(&str, f64, f64)> {
    scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect()
}

#[test]
fn normalized_breaks_trim_spaces_and_keep_only_explicit_empty_lines() {
    let scene = rows("\t \r\n AB \t CD \t\r \n\t  EF \t\n  ", 50.);
    assert_eq!(positions(&scene), [("AB CD", 0., 20.), ("EF", 0., 60.)]);
    assert_eq!(scene.height, 80.);
    assert_eq!(rows(" \t \n \t \n ", 50.).height, 40.);
    assert_eq!(rows(" \t ", 50.).height, 0.);
    assert_eq!(
        positions(&rows("AB \t CD\n EF", 49.)),
        [("AB", 0., 0.), ("CD", 0., 20.), ("EF", 0., 40.)]
    );
}

#[test]
fn inherited_breaks_slice_nested_links_and_preserve_hit_edges() {
    let scene = rows(
        "<a id=outer href=next style='padding:0 3px;background:blue'>A \t\
        <b id=inner style='padding:0 2px;background:red'>\n\t B  C\t\
        <span hidden>ignored\n</span></b> \n D</a>",
        34.,
    );
    assert_eq!(
        positions(&scene),
        [("A", 3., 0.), ("B C", 0., 20.), ("D", 0., 40.)]
    );
    assert_eq!(scene.anchors["outer"], 0.);
    assert_eq!(scene.anchors["inner"], 0.);
    for (y, end) in [(10., 15.), (30., 32.), (50., 13.)] {
        assert_eq!(scene.hit_test(end - 1., y), Some(0));
        assert_eq!(scene.hit_test(end, y), None);
    }
}

#[test]
fn mixed_modes_share_pending_spaces_but_only_the_newline_owner_forces_a_break() {
    let scene = rows(
        "A<span style='white-space:nowrap'> \t B \n C  </span>\
        <span>\n</span> \tD<span style='white-space:normal'>\n E</span>\
        <br> \t<span style='white-space:pre'> F  \n  G</span> \t\nH",
        30.,
    );
    assert_eq!(
        positions(&scene),
        [
            ("A B C", 0., 0.),
            ("D E", 0., 20.),
            (" F  ", 0., 40.),
            ("  G", 0., 60.),
            ("H", 0., 80.)
        ]
    );
    let nested = render(
        "<body style='margin:0;line-height:20px;white-space:nowrap'>A \
        <span style='white-space:pre-line'> B\nC D</span> E",
        20.,
    );
    assert_eq!(
        positions(&nested),
        [
            ("A", 0., 0.),
            ("B", 0., 20.),
            ("C", 0., 40.),
            ("D E", 0., 60.)
        ]
    );
}

#[test]
fn aliases_match_explicit_break_geometry_and_pinned_pixels() {
    for width in [32, 320] {
        let draw = |value: &str, text: &str| {
            let source = format!(
                "<body style='margin:0;line-height:20px;white-space:nowrap;white-space:{value}'>\
                <a href=next style='background:blue;color:white'>{text}</a>"
            );
            let doc = parse([source.as_bytes()], None).unwrap();
            let styles = crate::css::compute(&doc, &|_| None);
            let mut painter = Painter::new().unwrap();
            let scene = layout(&doc, &styles, width as f64, &|s, f| painter.measure(s, f));
            let view = View {
                width,
                height: 100,
                scale: 1.,
                scroll: 0.,
                focus: None,
            };
            let frame = painter.render(&scene, &Images::default(), view).unwrap();
            (scene, frame)
        };
        let expected = draw("normal", "AB CD<br><br>EF GH");
        assert_eq!(expected.0.height, if width == 32 { 100. } else { 60. });
        for alias in [
            "pre-line",
            "preserve-breaks",
            "wrap preserve-breaks",
            "preserve-breaks wrap",
        ] {
            let actual = draw(alias, "  AB\t CD \t\n \n EF   GH  ");
            assert!(actual.0 == expected.0, "{alias} at {width}");
            assert!(actual.1 == expected.1, "{alias} at {width}");
        }
    }
}

#[test]
fn many_blank_lines_do_not_become_spaces_or_text_runs() {
    let source = format!("left{}right", " \t\n \t".repeat(10_000));
    let scene = rows(&source, 100.);
    assert_eq!(
        positions(&scene),
        [("left", 0., 0.), ("right", 0., 200_000.)]
    );
    assert_eq!(scene.height, 200_020.);
}

#[test]
fn explicit_breaks_bound_each_run_without_bypassing_paint_limits() {
    let mut painter = Painter::new().unwrap();
    let view = View {
        width: 80,
        height: 60,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    for size in [4095, 4096, 4097] {
        let word = "i".repeat(size);
        let source = format!(
            "<body style='margin:0;line-height:20px;white-space:pre-line'>{word} \t\n \n {word}"
        );
        let doc = parse([source.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let scene = layout(&doc, &styles, 80., &|s, f| painter.measure(s, f));
        assert_eq!(scene.runs.len(), 2);
        assert!(scene.runs.iter().all(|run| run.text == word));
        assert_eq!(scene.runs[1].y, 40.);
        let images = Images::default();
        let result = painter.render(&scene, &images, view);
        if size > 4096 {
            assert_eq!(result.unwrap_err(), PaintError::InvalidGeometry);
        } else {
            assert!(result.unwrap().iter().any(|&byte| byte != 255));
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view, || true)
                    .unwrap_err(),
                PaintError::Cancelled
            );
        }
    }
}

#[test]
fn a_closing_edge_cannot_restore_whitespace_following_a_newline() {
    for tail in [
        " \t</a>  B C",
        "</a><span style='white-space:normal'>  B C</span>",
    ] {
        let scene = rows(
            &format!("<a href=x style='padding-right:2px'>A\n{tail}"),
            32.,
        );
        assert_eq!(positions(&scene), [("A", 0., 0.), ("B C", 2., 20.)]);
        assert_eq!(scene.hit_test(2., 25.), None);
    }
}

#[test]
fn padded_whitespace_only_spans_cannot_keep_spaces_before_a_break() {
    for count in [1, 2] {
        let span = "<a href=x style='padding:0 2px'> \t</a> ".repeat(count);
        let empty = span.replace(" \t</a> ", "</a>");
        for width in [10., 100.] {
            let scene = rows(&format!("A{span}\nB"), width);
            assert_eq!(positions(&scene), [("A", 0., 0.), ("B", 0., 20.)]);
            assert_eq!(scene, rows(&format!("A{empty}\nB"), width));
        }
    }
}
