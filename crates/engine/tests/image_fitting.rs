//! Compare sampled pixels with the original 120 × 60 pattern. Using the
//! decoded source here isolates placement from the PNG decoder.
use engine::{
    css, html,
    image::Images,
    layout::Scene,
    paint::{PaintError, Painter, View},
    styled::{self, Picture},
};

const PNG: &[u8] = include_bytes!("../../../tests/fixtures/pattern.png");
const VIEW: View = View {
    width: 160,
    height: 120,
    scale: 1.,
    scroll: 0.,
    focus: None,
};

fn layout(markup: &str) -> Scene {
    let source = format!("<!doctype html><body style='margin:0'>{markup}");
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let image = Picture {
        width: 120,
        height: 60,
        index: 0,
    };
    styled::with_images(&doc, &styles, 160., &|s, _| s.len() as f64 * 8., &|_| {
        Some(image)
    })
}

fn photo(css: &str) -> Scene {
    layout(&format!(
        "<a href=story><img style='display:block;width:80px;height:80px;background:black;{css}' src=p></a>"
    ))
}

fn images() -> Images {
    let mut images = Images::default();
    images.decode(PNG).unwrap();
    images
}

/// Source cells under one pixel and the share of each: everything it covers
/// when shrinking, and the nearest two centers when growing.
fn covered(at: f64, step: f64, count: usize) -> Vec<(usize, f64)> {
    let last = count - 1;
    if step == 1. {
        return vec![(at as usize, 1.)];
    }
    if step < 1. {
        let center = (at - 0.5).clamp(0., last as f64);
        let (low, share) = (center.floor(), center.fract());
        let low = low as usize;
        return vec![(low, 1. - share), ((low + 1).min(last), share)];
    }
    let (from, to) = ((at - step / 2.).max(0.), (at + step / 2.).min(count as f64));
    (from as usize..=(to as usize).min(last))
        .map(|i| {
            let part = to.min(i as f64 + 1.) - from.max(i as f64);
            (i, part.max(0.) / (to - from))
        })
        .collect()
}

#[test]
fn fitted_photos_sample_the_source_and_keep_the_entire_link() {
    let images = images();
    let source = &images.get(0).unwrap().rgba;
    let mut paint = Painter::new().unwrap();
    for (css, left, top, width, height) in [
        ("", 0., 0., 80., 80.),
        ("object-fit:contain", 0., 20., 80., 40.),
        ("object-fit:cover", -40., 0., 160., 80.),
        ("object-fit:scale-down", 0., 20., 80., 40.),
        ("object-fit:none", -20., 10., 120., 60.),
        (
            "object-fit:cover;object-position:right",
            -80.,
            0.,
            160.,
            80.,
        ),
        (
            "object-fit:contain;object-position:bottom left",
            0.,
            40.,
            80.,
            40.,
        ),
        (
            "object-fit:contain;object-position:25% 20%",
            0.,
            8.,
            80.,
            40.,
        ),
        (
            "object-fit:none;object-position:top 3px right 8px",
            -48.,
            3.,
            120.,
            60.,
        ),
        (
            "object-fit:none;object-position:right 10% bottom 20%",
            -36.,
            16.,
            120.,
            60.,
        ),
        (
            "object-fit:none;object-position:1rem -4px",
            16.,
            -4.,
            120.,
            60.,
        ),
        ("object-position:8px 5px", 8., 5., 80., 80.),
    ] {
        let scene = photo(css);
        let frame = paint.render(&scene, &images, VIEW).unwrap();
        assert_eq!(scene.height, 80., "{css}");
        for y in 0..90 {
            for x in 0..90 {
                let linked = x < 80 && y < 80;
                let u = (x as f64 + 0.5 - left) / width;
                let v = (y as f64 + 0.5 - top) / height;
                let expected = if !linked {
                    [255.; 3]
                } else if (0.0..1.).contains(&u) && (0.0..1.).contains(&v) {
                    let across = covered(u * 120., 120. / width, 120);
                    let down = covered(v * 60., 60. / height, 60);
                    std::array::from_fn(|c| {
                        let cell = |j: usize, i: usize| f64::from(source[4 * (j * 120 + i) + c]);
                        let row = |j| across.iter().map(|&(i, w)| w * cell(j, i)).sum::<f64>();
                        down.iter().map(|&(j, w)| w * row(j)).sum()
                    })
                } else {
                    [0.; 3]
                };
                let i = (y * VIEW.width + x) * 4;
                // Weights are whole parts of 128, so a sum can miss by a few.
                let near = expected
                    .iter()
                    .zip(&frame[i..])
                    .all(|(want, got): (&f64, _)| (want - f64::from(*got)).abs() <= 3.);
                let got = &frame[i..i + 4];
                assert!(
                    near && got[3] == 255,
                    "{css} at {x},{y}: {got:?} {expected:?}"
                );
                assert_eq!(
                    scene.hit_test(x as f64, y as f64),
                    linked.then_some(0),
                    "{css}"
                );
            }
        }
    }
}

#[test]
fn bad_declarations_leave_the_previous_choice_and_position() {
    let baseline = photo("object-fit:none;object-position:top left");
    for extra in [
        "object-fit:cover contain",
        "object-fit:crop",
        "object-position:left right",
        "object-position:top 20px",
        "object-position:20% left",
        "object-position:bottom top",
        "object-position:left 10px top",
        "object-position:1px 2px 3px 4px",
    ] {
        let css = format!("object-fit:none;object-position:left top;{extra}");
        assert_eq!(photo(&css), baseline, "{extra}");
    }
    assert_eq!(
        photo("object-fit:none;object-fit:unset;object-position:initial"),
        photo("")
    );
    assert_eq!(
        photo("object-fit:var(--fit);--fit:none;object-position:0 0"),
        baseline
    );
}

#[test]
fn scroll_scale_and_cancellation_use_the_original_content_box() {
    let scene = photo("object-fit:cover;object-position:right");
    let images = images();
    let mut paint = Painter::new().unwrap();
    let view = View {
        scale: 2.,
        height: 160,
        ..VIEW
    };
    assert_eq!(
        paint.render_with_cancel(&scene, &images, view, || true),
        Err(PaintError::Cancelled)
    );
    let full = paint.render(&scene, &images, view).unwrap();
    let band = paint
        .render(
            &scene,
            &images,
            View {
                height: 60,
                scroll: 50.,
                ..view
            },
        )
        .unwrap();
    assert_eq!(band, full[100 * 160 * 4..]);
    let focused = paint
        .render(
            &scene,
            &images,
            View {
                focus: Some(0),
                ..view
            },
        )
        .unwrap();
    assert_eq!(&focused[..4], [0, 92, 209, 255]);
}

#[path = "image_fitting/placement.rs"]
mod placement;
