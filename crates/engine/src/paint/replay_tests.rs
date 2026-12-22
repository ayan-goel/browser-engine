use super::{tests::viewport, *};
use crate::{css, html, layout, styled};

fn styled_scene(painter: &Painter, width: f64, color: &str, text: &str) -> (Scene, Images) {
    let mut images = Images::default();
    let index = images
        .decode(include_bytes!("../../../../tests/fixtures/pattern.png"))
        .unwrap();
    let picture = styled::Picture {
        index,
        width: 120,
        height: 60,
    };
    let source = format!(
        "<body style='margin:0'><main style='padding:4px;border:2px solid #123456;background-color:#ffcc00'>\
        <img src='pattern.png' style='display:block'>\
        <a href='next' style='color:{color}'>{text} <b>bold</b> <em>italic</em> <code>mono</code>\
        <br>Second line of a link</a></main></body>"
    );
    let document = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&document, &|_| None);
    let scene = styled::with_images(
        &document,
        &styles,
        width,
        &|s, f| painter.measure(s, f),
        &|_| Some(picture),
    );
    (scene, images)
}

fn compare(
    painter: &mut Painter,
    scene: &Scene,
    images: &Images,
    view: View,
    color: &str,
    text: &str,
) -> Vec<u8> {
    let actual = painter.render(scene, images, view).unwrap();
    let mut fresh = Painter::new().unwrap();
    let (reference, store) = styled_scene(&fresh, view.width as f64 / view.scale, color, text);
    assert_eq!(scene, &reference);
    let expected = fresh.render(&reference, &store, view).unwrap();
    // The same pinned CPU path is deterministic, so any channel difference
    // reveals a stale mask or retained geometry, with no tolerance for noise.
    assert!(actual == expected);
    actual
}

#[test]
fn styled_replay_matches_full_recomputation() {
    let mut painter = Painter::new().unwrap();
    let text = "Cafe\u{301} AV";
    let (scene, images) = styled_scene(&painter, 320., "blue", text);
    let view = viewport(320, 130);
    let pixels = compare(&mut painter, &scene, &images, view, "blue", text);
    let pixel = |x: usize, y: usize| &pixels[(y * 320 + x) * 4..][..4];
    assert_eq!(pixel(0, 0), [18, 52, 86, 255]);
    assert_eq!(pixel(2, 2), [255, 204, 0, 255]);
    assert_eq!(pixel(6, 6), [239, 106, 68, 255]);
    assert_eq!(pixel(125, 65), [30, 118, 138, 255]);

    // Reuse the scene itself when only the viewport changes.
    for view in [
        View {
            scroll: 33.75,
            focus: Some(0),
            ..view
        },
        View {
            scale: 2.,
            ..viewport(640, 260)
        },
    ] {
        compare(&mut painter, &scene, &images, view, "blue", text);
    }
    let (red, images) = styled_scene(&painter, 320., "red", text);
    assert_eq!(scene.runs, red.runs);
    assert!(pixels != compare(&mut painter, &red, &images, view, "red", text));

    let edit = "A longer link with a missing glyph 😀";
    for (width, scale) in [(1024, 1.), (320, 1.25), (320, 3.)] {
        let view = View {
            scale,
            ..viewport(width, 360)
        };
        let (changed, images) = styled_scene(&painter, width as f64 / scale, "red", edit);
        compare(&mut painter, &changed, &images, view, "red", edit);
    }
}

#[test]
fn original_reader_replays_focus_and_backing_scale() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let source = include_bytes!("../../../../tests/fixtures/index.html");
    let document = html::parse([source.as_slice()], None).unwrap();
    let scene = layout::layout(&document, 320., &|s, f| painter.measure(s, f));
    let bounds = scene.link_bounds(0).unwrap();
    for scale in [0.5, 1., 2., 6.] {
        let view = View {
            scale,
            scroll: bounds.y,
            focus: Some(0),
            ..viewport(600, 240)
        };
        let replay = painter.render(&scene, &images, view).unwrap();
        let fresh = Painter::new()
            .unwrap()
            .render(&scene, &images, view)
            .unwrap();
        assert!(fresh == replay);
        assert!(replay.chunks_exact(4).any(|p| p == [0, 0, 238, 255]));
    }
}

#[test]
fn cancelled_text_and_invalid_sizes_recover() {
    let mut painter = Painter::new().unwrap();
    let (mut scene, images) = styled_scene(&painter, 320., "blue", "cancel here");
    let view = viewport(320, 140);
    let mut checks = 0;
    let first = scene
        .items
        .iter()
        .position(|i| matches!(i.paint, Paint::Text { .. }))
        .unwrap();
    // Advance past the frame, preceding items and first glyph into a cold run.
    assert_eq!(
        painter.render_with_cancel(&scene, &images, view, || {
            checks += 1;
            checks == first + 5
        }),
        Err(PaintError::Cancelled)
    );
    compare(&mut painter, &scene, &images, view, "blue", "cancel here");
    scene.runs[0].font.size = 513.;
    assert_eq!(
        painter.render(&scene, &images, view),
        Err(PaintError::Font(FontError::InvalidSize))
    );
}
