use super::*;

fn view() -> View {
    View {
        width: 160,
        height: 80,
        scale: 1.,
        scroll: 0.,
        focus: None,
    }
}

#[test]
fn transformed_ink_matches_larger_type_and_twice_wide_columns() {
    let page = |value: &str, size| {
        layout(
            &format!(
                "<body style='margin:0'><div style='width:64px;height:32px;font:{size}px/1 monospace;\
        transform:{value}'><a id=target href=x>Hi</a></div>"
            ),
            160.,
        )
    };
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let normal = page("none", 16);
    let large = page("translate(32px,16px) scale(2)", 16);
    let wide = page("translateX(32px) scaleX(2)", 16);
    assert_eq!(large.runs[0].font.size, 32.);
    assert_eq!(wide.runs[0].width, normal.runs[0].width * 2.);
    assert_eq!(wide.runs[0].bounds(), wide.link_bounds(0).unwrap());
    let draw = |p: &mut Painter, scene: &Scene| p.render(scene, &images, view()).unwrap();
    assert_eq!(
        draw(&mut painter, &large),
        draw(&mut painter, &page("none", 32))
    );
    let narrow = draw(&mut painter, &normal);
    let pixels = draw(&mut painter, &wide);
    assert!(narrow.iter().any(|&n| n != 255));
    for (a, b) in narrow
        .as_chunks::<640>()
        .0
        .iter()
        .zip(pixels.as_chunks::<640>().0.iter())
    {
        for (src, dst) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<8>().0.iter()) {
            assert_eq!(dst[..], src.repeat(2));
        }
    }
    let big = page("translate(32px,16px) scale(2)", 300);
    assert!(matches!(
        painter.render(&big, &images, view()),
        Err(PaintError::Font(_))
    ));
}

#[test]
fn control_clips_move_with_descendants_and_replay_at_band_offsets() {
    let scene = layout(
        "<body style='margin:0'><div style='width:32px;height:16px;\
        transform:translate(24px,16px) scale(2)'><a href=next><input value=LongLabel \
        style='width:16px;height:16px;border:none;display:block'></a></div>",
        160.,
    );
    let text = scene.items.iter().find(|i| i.clip.is_some()).unwrap();
    let clip = text.clip.unwrap();
    assert_eq!(
        (clip.x, clip.y, clip.width, clip.height),
        (16., 8., 16., 32.)
    );
    assert_eq!(scene.hit_test(16., 20.), Some(0));
    assert_eq!(scene.hit_test(50., 20.), None);
    let mut p = Painter::new().unwrap();
    let images = Images::default();
    assert_eq!(
        p.render_with_cancel(&scene, &images, view(), || true),
        Err(PaintError::Cancelled)
    );
    let full = p.render(&scene, &images, view()).unwrap();
    let band = p
        .render_window(
            &scene,
            &images,
            View {
                height: 20,
                ..view()
            },
            12,
        )
        .unwrap();
    assert_eq!(band, full[12 * 640..32 * 640]);
}

#[test]
fn stretched_mask_cancels_during_warm_replay_and_preserves_the_next_band() {
    let scene = layout(
        "<body style='margin:0'><div style='width:48px;transform:translateX(24px) scaleX(2)'>\
        <a href=next>Hi</a></div>",
        160.,
    );
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let v = View {
        scale: 2.,
        focus: Some(0),
        ..view()
    };
    let full = painter.render(&scene, &images, v).unwrap();
    assert_eq!(scene.items.len(), 2);
    assert_eq!(scene.items[0].link, None);
    assert_eq!(scene.items[1].link, Some(0));
    // The frame, transparent owner and text each poll once. The fifth
    // interrupts the second ink row after the first row has been written.
    let mut polls = 0;
    let result = painter.render_with_cancel(&scene, &images, v, || {
        polls += 1;
        polls == 5
    });
    assert_eq!(result, Err(PaintError::Cancelled));
    let band = View { height: 24, ..v };
    let window = painter.render_window(&scene, &images, band, 8).unwrap();
    assert_eq!(window, full[8 * 640..32 * 640]);
    assert_eq!(
        painter
            .render(&scene, &images, View { scroll: 4., ..band })
            .unwrap(),
        window
    );
}

#[test]
fn each_axis_obeys_the_physical_font_ceiling() {
    for (i, size) in [255.5, 256., 256.5].into_iter().enumerate() {
        for transform in ["translateX(20px) scaleX(2)", "translateY(20px) scaleY(2)"] {
            let scene = layout(
                &format!(
                    "<body style='margin:0'><div style='width:40px;height:40px;\
                font-size:{size}px;transform:{transform}'>A</div>"
                ),
                160.,
            );
            let result = Painter::new()
                .unwrap()
                .render(&scene, &Images::default(), view());
            if i == 2 {
                assert_eq!(
                    result,
                    Err(PaintError::Font(engine::font::FontError::InvalidSize))
                );
            } else {
                result.unwrap();
            }
        }
    }
}

#[test]
fn translated_picture_retains_its_original_source_grid() {
    let mut images = Images::default();
    let index = images
        .decode(include_bytes!("../../../../tests/fixtures/pattern.gif"))
        .unwrap();
    let source = b"<body style='margin:0'><a href=x style='display:block;width:4px;\
        transform:translate(4px,2px) scaleX(2)'><img style='display:block' src=p></a>";
    let doc = html::parse([source.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::with_images(&doc, &styles, 160., &|_, _| unreachable!(), &|_| {
        Some(styled::Picture {
            index,
            width: 4,
            height: 3,
        })
    });
    let pixels = Painter::new()
        .unwrap()
        .render(&scene, &images, view())
        .unwrap();
    // The top row is red, green, blue, transparent. The doubled image
    // starts at x=2 and the transparent final column still owns its link.
    for (x, color) in [
        (1, [255; 4]),
        (2, [255, 0, 0, 255]),
        (3, [255, 0, 0, 255]),
        (4, [0, 255, 0, 255]),
        (7, [0, 0, 255, 255]),
        (9, [255; 4]),
        (10, [255; 4]),
    ] {
        let at = 4 * (320 + x);
        assert_eq!(&pixels[at..at + 4], color);
        assert_eq!(
            scene.hit_test(x as f64, 2.),
            (2..10).contains(&x).then_some(0)
        );
    }
}

#[test]
fn atomic_parent_rebases_the_stretched_run_after_an_earlier_sibling() {
    let scene = layout(
        "<body style='margin:0'>A<span style='display:inline-block;width:32px'>\
        <div style='transform:scaleX(1.5)'><a href=x>B</a></div></span>",
        160.,
    );
    let item = scene
        .items
        .iter()
        .find(|item| item.link == Some(0))
        .unwrap();
    assert!(matches!(
        item.paint,
        engine::layout::Paint::StretchedText {
            run: 1,
            stretch: 1.5,
            ..
        }
    ));
    assert_eq!(item.bounds, scene.runs[1].bounds());
}
