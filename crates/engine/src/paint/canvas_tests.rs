//! The page background past its content, as CSS Backgrounds 3 §2.11 asks.
use super::*;
use crate::{css, html, styled};

fn draw(source: &str, (width, height): (usize, usize), scale: f64, top: usize) -> Vec<u8> {
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let mut painter = Painter::new().unwrap();
    let layout = width as f64 / scale;
    let scene = styled::layout(&doc, &styles, layout, &|s, f| painter.measure(s, f));
    let view = View {
        width,
        height,
        scale,
        scroll: 0.,
        focus: None,
    };
    let images = Images::default();
    painter.render_window(&scene, &images, view, top).unwrap()
}

fn pixel(frame: &[u8], width: usize, x: usize, y: usize) -> [u8; 3] {
    let at = (y * width + x) * 4;
    frame[at..at + 3].try_into().unwrap()
}

#[test]
fn root_or_body_color_covers_margins_and_the_space_below() {
    let red = [255, 0, 0];
    for (source, expected) in [
        ("<body style='background:#f00'><p>x", red),
        ("<html style='background:#f00'><body><p>x", red),
        // The root's own background wins, and the body keeps its box.
        (
            "<html style='background:#f00'><body style='background:#00f'><p>x",
            red,
        ),
        ("<body style='background:#f00;border-radius:9px'><p>x", red),
        ("<body style='background:#f00;width:20px;height:5px'>", red),
        ("<body><p style='background:#f00'>x", [255; 3]),
        ("<html style='display:none;background:#f00'>", [255; 3]),
        ("<body style='display:none;background:#f00'>", [255; 3]),
    ] {
        for scale in [1., 2.] {
            let frame = draw(source, (80, 200), scale, 0);
            for (x, y) in [(0, 0), (79, 0), (0, 199), (79, 199)] {
                assert_eq!(pixel(&frame, 80, x, y), expected, "{source} {x},{y}");
            }
            // A band that starts past the end is still this page.
            let below = draw(source, (80, 20), scale, 5000);
            assert_eq!(pixel(&below, 80, 40, 10), expected, "{source}");
        }
    }
    let both = "<html style='background:#f00'><body style='background:#00f;height:9px'>";
    assert_eq!(pixel(&draw(both, (80, 60), 1., 0), 80, 40, 10), [0, 0, 255]);
}

#[test]
fn translucent_color_is_painted_once() {
    let source = "<body style='background:rgba(255,0,0,.5);height:20px'>";
    let frame = draw(source, (60, 80), 1., 0);
    let (inside, below) = (pixel(&frame, 60, 30, 12), pixel(&frame, 60, 30, 70));
    assert_eq!(inside, below);
    assert_eq!(inside, [255, 127, 127]);
}

#[test]
fn a_gradient_spans_the_page_and_repeats_below_it() {
    let source = "<body style='margin:0;height:40px;background:linear-gradient(#000,#fff)'>";
    let frame = draw(source, (30, 100), 1., 0);
    for y in 0..40 {
        assert_eq!(pixel(&frame, 30, 3, y), pixel(&frame, 30, 3, y + 40), "{y}");
    }
    assert!(pixel(&frame, 30, 0, 1)[0] <= 10 && pixel(&frame, 30, 0, 38)[0] >= 245);
    // Adjacent windows join exactly.
    assert_eq!(draw(source, (30, 50), 1., 50), frame[30 * 50 * 4..]);
    let across =
        "<body style='margin:0;height:9px;background:linear-gradient(to right,#000,#fff)'>";
    let frame = draw(across, (30, 100), 1., 0);
    assert_eq!(pixel(&frame, 30, 7, 2), pixel(&frame, 30, 7, 99));
    // An empty page has no box to size a gradient by.
    draw(
        "<html style='background:linear-gradient(#000,#fff)'><body style='margin:0'>",
        (9, 9),
        1.,
        0,
    );
}
