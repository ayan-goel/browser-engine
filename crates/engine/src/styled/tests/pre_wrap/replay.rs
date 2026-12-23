use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

fn view(width: usize) -> View {
    View {
        width,
        height: 120,
        scale: 1.,
        scroll: 0.,
        focus: None,
    }
}

#[test]
fn aliases_match_explicit_break_scenes_and_pinned_frames() {
    for width in [40, 320] {
        let draw = |mode: &str, content: &str| {
            let page = format!(
                "<body style='margin:0;line-height:20px;white-space:{mode}'>\
                <a href=x style='background:blue;padding:0 2px;color:white'>{content}</a>"
            );
            let doc = parse([page.as_bytes()], None).unwrap();
            let styles = crate::css::compute(&doc, &|_| None);
            let mut painter = Painter::new().unwrap();
            let scene = layout(&doc, &styles, width as f64, &|s, f| painter.measure(s, f));
            let frame = painter
                .render(&scene, &Images::default(), view(width))
                .unwrap();
            (scene, frame)
        };
        let explicit = if width == 40 {
            "AB  <br>CD<br><br>EF  "
        } else {
            "AB  CD<br><br>EF  "
        };
        let expected = draw("pre", explicit);
        assert_eq!(expected.0.height, if width == 40 { 80. } else { 60. });
        for mode in ["pre-wrap", "preserve", "wrap preserve", "preserve wrap"] {
            let actual = draw(mode, "AB  CD\n\nEF  ");
            assert_eq!(actual.0, expected.0);
            assert!(actual.1 == expected.1, "{mode} at {width}");
        }
    }
}

#[test]
fn a_long_preserved_sequence_is_measured_as_a_group() {
    use std::cell::Cell;
    let spaces = " ".repeat(10_000);
    let page = format!("<body style='margin:0;white-space:pre-wrap'>A B{spaces}C");
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let measured = Cell::new(0);
    let scene = layout(&doc, &styles, 30., &|s, _| {
        measured.set(measured.get() + s.len());
        s.len() as f64 * 10.
    });
    assert_eq!(scene.runs[0].text.len(), 10003);
    assert_eq!(scene.runs[1].text, "C");
    // Counting measured bytes detects repeated prefix scans without relying on elapsed time.
    assert!(measured.get() < 5 * spaces.len());
}

#[test]
fn preserved_spaces_share_the_font_limit_and_replay_cancels() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for count in [4095, 4096, 4097] {
        let page = format!(
            "<body style='margin:0;white-space:pre-wrap'>A{}B",
            " ".repeat(count - 1)
        );
        let doc = parse([page.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let scene = layout(&doc, &styles, 80., &|s, f| painter.measure(s, f));
        assert_eq!(scene.runs[0].text.len(), count);
        assert_eq!(scene.runs[1].text, "B");
        let frame = painter.render(&scene, &images, view(80));
        if count > 4096 {
            assert_eq!(frame.unwrap_err(), PaintError::InvalidGeometry);
        } else {
            assert!(frame.unwrap().iter().any(|&v| v != 255));
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view(80), || true)
                    .unwrap_err(),
                PaintError::Cancelled
            );
        }
    }
}

#[test]
fn tab_runs_obey_font_limits_even_outside_the_view() {
    let mut painter = Painter::new().unwrap();
    for count in [4095, 4096, 4097] {
        let page = format!(
            "<body style='margin:0;white-space:pre-wrap'>A<div style='margin-top:200px'>{}</div>",
            "\t".repeat(count)
        );
        let doc = parse([page.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let scene = layout(&doc, &styles, 80., &|s, f| painter.measure(s, f));
        assert_eq!(scene.runs.len(), 2);
        let frame = painter.render(&scene, &Images::default(), view(80));
        if count == 4097 {
            assert_eq!(frame.err(), Some(PaintError::InvalidGeometry));
        } else {
            assert!(frame.is_ok());
        }
    }
}

#[test]
fn tabs_move_text_without_painting_replacement_glyphs() {
    let mut painter = Painter::new().unwrap();
    let mut paint = |content: &str| {
        let page = format!(
            "<body style='margin:0;white-space:pre-wrap;line-height:24px'>\
             <a href=x style='text-decoration:none;color:red'>{content}</a>"
        );
        let doc = parse([page.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let scene = layout(&doc, &styles, 100., &|s, f| painter.measure(s, f));
        assert_eq!(scene.hit_test(31., 12.), Some(0));
        painter
            .render(&scene, &Images::default(), view(100))
            .unwrap()
    };
    // The pinned 16 px regular face has a 4 px space and an integral first stop.
    assert!(paint("\tX") == paint("        X"));
}
