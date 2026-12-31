use super::*;
use crate::layout::{Item, Paint, Rect, Scene};

const WHITE: [u8; 4] = [255; 4];
const DARK: [u8; 4] = [10, 20, 30, 255];

pub(super) fn viewport(width: usize, height: usize) -> View {
    View {
        width,
        height,
        scroll: 0.,
        scale: 1.,
        focus: None,
    }
}

pub(super) fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn item(bounds: Rect, paint: Paint) -> Item {
    Item {
        bounds,
        paint,
        link: None,
        clip: None,
    }
}

fn dark(bounds: Rect) -> Item {
    item(
        bounds,
        Paint::Fill {
            color: u32::from_be_bytes(DARK),
        },
    )
}

#[test]
fn ordered_alpha_fills_respect_half_open_clips_at_pixel_centers() {
    let bounds = rect(-5., 0., 20., 20.);
    let mut overlay = item(bounds, Paint::Fill { color: 0xff000080 });
    overlay.clip = Some(rect(0.25, 1.5, 1., 0.5));
    overlay.link = Some(0);
    let scene = Scene {
        items: vec![dark(rect(0., 1., 1., 1.)), overlay],
        links: vec!["next".into()],
        ..Scene::default()
    };
    let view = View {
        scale: 2.,
        scroll: 1.25,
        ..viewport(3, 2)
    };
    let pixels = Painter::new()
        .unwrap()
        .render(&scene, &Images::default(), view)
        .unwrap();
    // At the right and bottom clip edges both paint and reverse hit testing
    // exclude the sample, even though the item's nominal box continues.
    assert_eq!(
        pixels,
        [
            [133, 10, 15, 255],
            [133, 10, 15, 255],
            WHITE,
            WHITE,
            WHITE,
            WHITE
        ]
        .as_flattened()
    );
    assert_eq!(scene.hit_test(0.25, 1.5), Some(0));
    assert_eq!(scene.hit_test(1.25, 1.5), None);
    assert_eq!(scene.hit_test(0.25, 2.), None);
}

#[test]
fn image_clipping_preserves_original_sampling_grid_and_transparency() {
    let mut images = Images::default();
    let index = images
        .decode(include_bytes!("../../../../tests/fixtures/pattern.gif"))
        .unwrap();
    let bounds = rect(-1., 0., 4., 3.);
    let mut picture = item(bounds, Paint::Image { index });
    picture.clip = Some(rect(-1., 1., 2., 2.));
    picture.link = Some(0);
    let mut scene = Scene {
        items: vec![dark(bounds), picture],
        links: vec!["next".into()],
        ..Scene::default()
    };
    let mut painter = Painter::new().unwrap();
    let view = View {
        scale: 2.,
        scroll: 1.,
        ..viewport(4, 4)
    };
    let pixels = painter.render(&scene, &images, view).unwrap();
    scene.items[1].clip = None;
    // The clip hides pixels and changes none of those it leaves.
    let whole = painter.render(&scene, &images, view).unwrap();
    for (row, full) in pixels.chunks(16).zip(whole.chunks(16)) {
        assert_eq!(row[..8], full[..8]);
        assert_eq!(row[8..], [DARK; 2].as_flattened()[..]);
    }
    // Ink that fades out keeps its own color above what lies beneath.
    assert_eq!(pixels[4..8], [2, 52, 165, 255]);
    let focused = View {
        focus: Some(0),
        ..view
    };
    assert_ne!(
        painter.render(&scene, &images, focused).unwrap(),
        painter.render(&scene, &images, view).unwrap()
    );
}

#[test]
fn invalid_views_and_resources_do_not_publish_or_poison_a_frame() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let bounds = rect(0., 0., 1., 1.);
    let mut scene = Scene {
        items: vec![dark(bounds)],
        ..Scene::default()
    };
    let view = viewport(1, 1);
    for bad in [
        viewport(0, 1),
        viewport(usize::MAX, 3),
        View { scale: 0., ..view },
        View {
            scale: f64::INFINITY,
            ..view
        },
        View {
            scroll: f64::NAN,
            ..view
        },
        View {
            scroll: -1.,
            ..view
        },
    ] {
        assert!(painter.render(&scene, &images, bad).is_err());
    }
    for bad in [
        item(bounds, Paint::Image { index: 0 }),
        item(
            bounds,
            Paint::Text {
                run: 1,
                color: None,
                underline: false,
            },
        ),
        dark(rect(f64::NAN, 0., 1., 1.)),
    ] {
        scene.items.push(bad);
        assert!(painter.render(&scene, &images, view).is_err());
        scene.items.pop();
    }
    // Cancellation at the final publication check must still discard output.
    let mut calls = 0;
    assert_eq!(
        painter.render_with_cancel(&scene, &images, view, || {
            calls += 1;
            calls == 3
        }),
        Err(PaintError::Cancelled)
    );
    assert_eq!(painter.render(&scene, &images, view).unwrap(), DARK);
}

#[test]
fn distant_items_keep_validation_and_cancellation_order() {
    let mut painter = Painter::new().unwrap();
    let view = viewport(2, 2);
    let images = Images::default();
    let above = rect(0., -2., 2., 2.);
    let below = rect(0., 2., 2., 2.);
    let mut scene = Scene {
        items: vec![
            item(above, Paint::Image { index: 0 }),
            dark(below),
            dark(rect(0., 0., 2., 2.)),
        ],
        ..Scene::default()
    };
    // The missing image touches the top edge without contributing a pixel.
    // Require the same checkpoints even on both excluded items.
    for stop in 1..=scene.items.len() + 2 {
        let mut calls = 0;
        let result = painter.render_with_cancel(&scene, &images, view, || {
            calls += 1;
            calls == stop
        });
        assert_eq!(result, Err(PaintError::Cancelled));
        assert_eq!(calls, stop);
    }
    assert_eq!(
        painter.render(&scene, &images, view).unwrap(),
        DARK.repeat(4)
    );
    for invalid in [
        rect(0., 2., -1., 1.),
        rect(f64::MAX, 2., f64::MAX, 1.),
        rect(f64::NAN, -10., 1., 1.),
    ] {
        scene.items[1].bounds = invalid;
        assert_eq!(
            painter.render(&scene, &images, view),
            Err(PaintError::InvalidGeometry)
        );
    }
    scene.items[1] = item(
        below,
        Paint::Text {
            run: 0,
            color: None,
            underline: false,
        },
    );
    assert_eq!(
        painter.render(&scene, &images, view),
        Err(PaintError::MissingRun)
    );
}
