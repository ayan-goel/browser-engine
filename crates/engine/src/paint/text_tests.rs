use super::{tests::*, *};
use crate::layout::{Font, Item, Paint, Run, Scene};

fn text_scene(text: &str, font: Font, width: f64) -> Scene {
    let run = Run {
        x: 4.,
        y: 0.,
        width,
        height: 48.,
        text: text.into(),
        font,
        link: None,
        effect: None,
    };
    Scene {
        items: vec![Item {
            bounds: run.bounds(),
            clip: None,
            link: None,
            paint: Paint::Text {
                run: 0,
                color: None,
                underline: false,
            },
        }],
        runs: vec![run],
        ..Scene::default()
    }
}

#[test]
fn all_eight_styles_have_real_ink_and_consistent_measurement() {
    let mut painter = Painter::new().unwrap();
    let mut frames = Vec::new();
    for mono in [false, true] {
        for bold in [false, true] {
            for italic in [false, true] {
                let font = Font {
                    mono,
                    bold,
                    italic,
                    size: 24.,
                };
                assert_eq!(
                    painter.measure("i", font) == painter.measure("W", font),
                    mono
                );
                let text = "Wié";
                let width = painter.measure(text, font);
                assert!(width > 0.);
                let mask = painter.faces[text::index(font)]
                    .rasterize(text, font.size)
                    .unwrap();
                assert_eq!(width, mask.advance);
                let scene = text_scene(text, font, width);
                let frame = painter
                    .render(&scene, &Images::default(), viewport(96, 48))
                    .unwrap();
                assert!(frame.iter().any(|&v| v != 255));
                assert!(!frames.contains(&frame));
                frames.push(frame);
            }
        }
    }
}

#[test]
fn metrics_center_ink_and_mask_coverage_modulates_color_alpha() {
    let mut painter = Painter::new().unwrap();
    let font = Font {
        size: 32.,
        ..Font::default()
    };
    let width = painter.measure("A", font);
    assert_eq!(width, 1479. / 64.);
    let mut scene = text_scene("A", font, width);
    scene.items[0].paint = Paint::Text {
        run: 0,
        color: Some(0xff000080),
        underline: false,
    };
    let pixels = painter
        .render(&scene, &Images::default(), viewport(32, 48))
        .unwrap();
    // The pinned 32 px ascent and descent place the baseline at row 35.
    // A reaches 1352/64 pixels above it, touching the last sample in row 13.
    let ink: Vec<_> = pixels
        .as_chunks::<{ 32 * 4 }>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, row)| row.iter().any(|&v| v < 255))
        .map(|(y, _)| y)
        .collect();
    assert_eq!((ink.first(), ink.last()), (Some(&13), Some(&34)));
    assert!(pixels.as_chunks::<4>().0.contains(&[255, 127, 127, 255]));
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[1] > 127 && p[1] < 255)
    );
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| p[0] == 255 && p[3] == 255)
    );
}

#[test]
fn focus_and_underlining_are_link_local_and_clipped() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let mut scene = text_scene("  ", Font::default(), 9.);
    scene.items[0].paint = Paint::Text {
        run: 0,
        color: None,
        underline: true,
    };
    scene.items[0].clip = Some(rect(5., 0., 2., 48.));
    scene.links.push("next".into());
    scene.items[0].link = Some(0);
    let plain = viewport(20, 48);
    let pixels = painter.render(&scene, &images, plain).unwrap();
    assert_eq!(
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| **p == [0, 0, 238, 255])
            .count(),
        2
    );
    let other = View {
        focus: Some(1),
        ..plain
    };
    assert_eq!(pixels, painter.render(&scene, &images, other).unwrap());
    let focused = painter
        .render(
            &scene,
            &images,
            View {
                focus: Some(0),
                ..plain
            },
        )
        .unwrap();
    assert_ne!(pixels, focused);
    for (i, p) in focused.as_chunks::<4>().0.iter().enumerate() {
        assert_eq!(*p != [255; 4], (5..7).contains(&(i % 20)));
    }
}

#[test]
fn negative_bearing_is_visible_until_explicitly_clipped() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = viewport(32, 48);
    let font = Font {
        size: 32.,
        ..Font::default()
    };
    let mut scene = text_scene("j", font, painter.measure("j", font));
    let full = painter.render(&scene, &images, view).unwrap();
    scene.items[0].clip = Some(rect(4., 0., 28., 48.));
    let clipped = painter.render(&scene, &images, view).unwrap();
    assert_ne!(full, clipped);
    for (a, b) in full
        .as_chunks::<128>()
        .0
        .iter()
        .zip(clipped.as_chunks::<128>().0)
    {
        assert_eq!(b[..16], [255; 16]);
        assert_eq!(a[16..], b[16..]);
    }
}

#[test]
fn scrolling_across_the_origin_translates_a_half_pixel_baseline() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = viewport(32, 48);
    let font = Font {
        size: 32.,
        ..Font::default()
    };
    let scene = text_scene("j", font, painter.measure("j", font));
    // From the pinned ascent and descent, shift the baseline to 0.5 and
    // then to -0.5. Descender pixels should translate by exactly one row.
    let scroll = 24. + (1825. - 443.) / 128. - 0.5;
    let before = painter
        .render(&scene, &images, View { scroll, ..view })
        .unwrap();
    let after = painter
        .render(
            &scene,
            &images,
            View {
                scroll: scroll + 1.,
                ..view
            },
        )
        .unwrap();
    assert!(before[128..].iter().any(|&v| v < 255));
    assert!(before[128..] == after[..after.len() - 128]);
}

#[test]
fn adjacent_bands_keep_overlapping_ink_outside_line_boxes() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let font = Font {
        size: 32.,
        ..Font::default()
    };
    let mut scene = text_scene("Mg", font, painter.measure("Mg", font));
    // Tight leading lets ink from both lines cross a window boundary.
    // Keep the overlay translucent so loss of either layer changes pixels.
    let mut upper = scene.items[0];
    upper.bounds.y = 14.;
    upper.bounds.height = 2.;
    let mut lower = upper;
    lower.bounds.y = 16.;
    lower.paint = Paint::Text {
        run: 0,
        color: Some(0xff000080),
        underline: false,
    };
    scene.items = vec![upper, lower];
    let whole = painter.render(&scene, &images, viewport(64, 32)).unwrap();
    let band = viewport(64, 16);
    for (local, y) in [(upper, 0), (lower, 16)] {
        let expected = &whole[y * 256..(y + 16) * 256];
        assert_eq!(
            painter.render_window(&scene, &images, band, y).unwrap(),
            expected
        );
        scene.items = vec![local];
        assert!(painter.render_window(&scene, &images, band, y).unwrap() != expected);
        scene.items = vec![upper, lower];
    }
}
