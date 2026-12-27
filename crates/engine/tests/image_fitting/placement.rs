//! Fitting changes source sampling only. Content boxes stay in layout coordinates.
use super::*;
use engine::layout::{Paint, Rect};

fn destination(scene: &Scene) -> (Rect, Rect) {
    scene
        .items
        .iter()
        .find_map(|item| match item.paint {
            Paint::FittedImage { destination, .. } => Some((item.bounds, destination.into())),
            _ => None,
        })
        .expect("fitted picture")
}

#[test]
fn formatting_contexts_and_inheritance_share_the_same_placement() {
    for display in ["inline", "block", "flex", "grid", "table-cell"] {
        let markup = format!(
            "<div style='display:{display};object-fit:cover;object-position:top right'>\
            <img src=p style='width:80px;height:80px;object-fit:inherit;object-position:inherit'></div>"
        );
        let (outer, crop) = destination(&layout(&markup));
        assert_eq!((outer.width, outer.height), (80., 80.), "{display}");
        assert_eq!(
            crop,
            Rect {
                x: -80.,
                y: 0.,
                width: 160.,
                height: 80.
            },
            "{display}"
        );
    }
    let scene = layout(
        "<div style='object-fit:cover;object-position:top'>\
        <img src=p style='width:80px;height:80px'></div>",
    );
    assert!(
        scene
            .items
            .iter()
            .any(|i| i.paint == Paint::Image { index: 0 })
    );
}

#[test]
fn scale_down_never_enlarges_and_transforms_scale_the_crop_once() {
    let plain = photo("width:150px;height:100px;object-fit:scale-down");
    let (_, dest) = destination(&plain);
    assert_eq!(
        dest,
        Rect {
            x: 15.,
            y: 20.,
            width: 120.,
            height: 60.
        }
    );
    let scaled = layout(
        "<div style='width:80px;transform:scale(2,0.5)'>\
        <img style='display:block;width:80px;height:80px;object-fit:cover'></div>",
    );
    let (outer, dest) = destination(&scaled);
    assert_eq!((outer.width, outer.height), (160., 40.));
    assert_eq!(
        dest,
        Rect {
            x: -80.,
            y: 0.,
            width: 320.,
            height: 40.
        }
    );
}

#[test]
fn crop_respects_ancestor_clip_and_preserves_alt_fallback() {
    let html = "<div style='width:50px;height:45px;overflow:hidden'><a href=story>\
       <img src=p alt=map style='display:block;width:80px;height:80px;object-fit:cover'></a></div>";
    let scene = layout(html);
    assert_eq!(scene.hit_test(49., 44.), Some(0));
    assert_eq!(scene.hit_test(50., 44.), None);
    assert_eq!(scene.hit_test(49., 45.), None);
    let doc = html::parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let missing = styled::layout(&doc, &styles, 160., &|s, _| s.len() as f64 * 8.);
    assert_eq!(missing.runs[0].text, "map");
}

#[test]
fn large_positions_are_bounded_and_invalid_geometry_fails_closed() {
    let images = images();
    let mut paint = Painter::new().unwrap();
    for n in ["16777215", "16777216", "16777217", "1e300"] {
        let scene = photo(&format!("object-fit:none;object-position:{n}px 0"));
        let (_, dest) = destination(&scene);
        assert_eq!(dest.x, n.parse::<f64>().unwrap().min(16_777_216.));
        assert_eq!(scene.hit_test(10., 10.), Some(0));
        assert_eq!(
            &paint.render(&scene, &images, VIEW).unwrap()[..4],
            [0, 0, 0, 255]
        );
    }
    let mut scene = photo("object-fit:none");
    for item in &mut scene.items {
        if let Paint::FittedImage { destination, .. } = &mut item.paint {
            destination.x = f32::NAN;
        }
    }
    assert_eq!(
        paint.render(&scene, &images, VIEW),
        Err(PaintError::InvalidGeometry)
    );
    assert!(
        paint
            .render(&photo("object-fit:none"), &images, VIEW)
            .is_ok()
    );
}

#[test]
fn left_center_and_right_select_distinct_source_columns() {
    let mut images = Images::default();
    let index = images
        .decode(include_bytes!("../../../../tests/fixtures/pattern.gif"))
        .unwrap();
    let mut paint = Painter::new().unwrap();
    for (position, first, last) in [
        ("left", [255, 0, 0, 255], [0, 255, 0, 255]),
        ("center", [0, 255, 0, 255], [0, 0, 255, 255]),
        ("right", [0, 0, 255, 255], [17, 34, 51, 255]),
    ] {
        // The last column is transparent. At the right edge the background
        // must show through without exposing pixels outside the image box.
        let markup = format!(
            "<!doctype html><body style='margin:0'><img src=p style='display:block;\
            width:2px;height:3px;object-fit:cover;object-position:{position};background:#112233'>"
        );
        let doc = html::parse([markup.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| None);
        let picture = Picture {
            index,
            width: 4,
            height: 3,
        };
        let scene = styled::with_images(&doc, &styles, 160., &|_, _| 0., &|_| Some(picture));
        let pixels = paint.render(&scene, &images, VIEW).unwrap();
        assert_eq!(&pixels[..4], first, "{position}");
        assert_eq!(&pixels[4..8], last, "{position}");
        assert_eq!(&pixels[8..12], [255; 4]);
    }
}

#[test]
#[cfg(target_pointer_width = "64")]
fn fitted_image_indices_cannot_wrap_to_an_existing_picture() {
    let doc = html::parse([b"<img src=p style='object-fit:contain'>".as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let images = images();
    let mut painter = Painter::new().unwrap();
    // Only slot zero exists. Truncating the first value above u32::MAX
    // would silently draw it for an invalid handle.
    for index in [
        u32::MAX as usize - 1,
        u32::MAX as usize,
        u32::MAX as usize + 1,
    ] {
        let picture = Picture {
            index,
            width: 120,
            height: 60,
        };
        let scene = styled::with_images(&doc, &styles, 160., &|_, _| 0., &|_| Some(picture));
        assert_eq!(
            painter.render(&scene, &images, VIEW),
            Err(PaintError::MissingImage)
        );
    }
}
