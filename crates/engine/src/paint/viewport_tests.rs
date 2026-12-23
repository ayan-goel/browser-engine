use super::tests::{rect, viewport};
use super::{Images, Paint, PaintError, Painter, Rect, Scene, View};
use crate::layout::Item;

fn fill(bounds: Rect, clip: Option<Rect>, color: u32) -> Item {
    Item {
        bounds,
        clip,
        link: None,
        paint: Paint::Fill { color },
    }
}

#[test]
fn only_an_empty_explicit_clip_can_hide_invalid_geometry() {
    let view = viewport(2, 2);
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let valid = rect(0., 0., 2., 2.);
    let invalid = rect(f64::NAN, 0., 2., 2.);
    let outside = rect(0., 2., 2., 1.);
    let mut scene = Scene {
        items: vec![fill(invalid, Some(outside), 0), fill(valid, None, 0xff)],
        ..Scene::default()
    };
    let black = [0, 0, 0, 255].repeat(4);
    assert_eq!(painter.render(&scene, &images, view).unwrap(), black);

    // A rejected clip takes precedence over the missing image. Cancellation
    // at this item must suppress both failures and discard the partial frame.
    scene.items[1].clip = Some(invalid);
    scene.items[1].paint = Paint::Image { index: 0 };
    let mut calls = 0;
    assert_eq!(
        painter.render_with_cancel(&scene, &images, view, || {
            calls += 1;
            calls == 3
        }),
        Err(PaintError::Cancelled)
    );
    assert_eq!(calls, 3);
    assert_eq!(
        painter.render(&scene, &images, view),
        Err(PaintError::InvalidGeometry)
    );
    scene.items[1].clip = None;
    assert_eq!(
        painter.render(&scene, &images, view),
        Err(PaintError::MissingImage)
    );
    scene.items[0].clip = None;
    assert_eq!(
        painter.render(&scene, &images, view),
        Err(PaintError::InvalidGeometry)
    );
    scene.items[0] = fill(valid, None, 0xff);
    scene.items[1].clip = Some(outside);
    assert_eq!(painter.render(&scene, &images, view).unwrap(), black);
}

#[test]
fn physical_band_and_item_clips_expire_independently() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = View {
        scale: 1.25,
        scroll: 0.75,
        ..viewport(3, 1)
    };
    let bounds = rect(0., 0., 4., 8.);
    // Only the center pixel of document row 2 lies inside the red clip.
    // The last unclipped layer must still cover the entire physical row.
    let clip = rect(0.8, 2.35, 0.8, 0.8);
    let mut scene = Scene {
        items: vec![
            fill(bounds, None, 0x000000ff),
            fill(bounds, Some(clip), 0xff0000ff),
            fill(bounds, None, 0x0000ff80),
        ],
        ..Scene::default()
    };
    let blue = [0, 0, 128, 255];
    let purple = [127, 0, 128, 255];
    for row in [2, 3, 1, 2] {
        let expected = if row == 2 { purple } else { blue };
        assert_eq!(
            painter.render_window(&scene, &images, view, row).unwrap(),
            [blue, expected, blue].as_flattened()
        );
    }
    scene.items.swap(1, 2);
    let narrow = View { width: 2, ..view };
    assert_eq!(
        painter.render_window(&scene, &images, narrow, 2).unwrap(),
        [blue, [255, 0, 0, 255]].as_flattened()
    );
}
