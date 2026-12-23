use super::*;

#[test]
fn rejects_empty_runs_invalid_ids_and_non_rtl_or_split_clusters() {
    let font = Font::bundled().unwrap();
    let draw = |text: &str, run: &[PositionedGlyph]| font.rasterize_rtl(text, 16., run, || false);
    assert_eq!(draw("", &[SPACE]), Err(Malformed));
    assert_eq!(draw("א", &[]), Err(Malformed));
    for id in [0, 2602, 65539, u32::MAX] {
        assert_eq!(draw("א", &[glyph(id, 0, 0)]), Err(Malformed));
    }
    assert!(draw("א", &[glyph(2601, 0, 0)]).is_ok());
    for cluster in [1, 3, 4, u32::MAX] {
        assert_eq!(draw("אב", &[glyph(3, cluster, 0)]), Err(Malformed));
    }
    assert_eq!(draw("אב", &[SPACE, glyph(3, 2, 0)]), Err(Malformed));
}

#[test]
fn bounds_source_output_and_size_independently() {
    let font = Font::bundled().unwrap();
    for n in 4095..=4097 {
        let draw =
            |text: &str, run: &[PositionedGlyph]| font.rasterize_rtl(text, 512., run, || false);
        let source = draw(&"א".repeat(n), &[SPACE]);
        let output = draw("א", &vec![SPACE; n]);
        for result in [source, output] {
            if n > 4096 {
                assert_eq!(result, Err(Limit));
            } else {
                assert!(result.unwrap().alpha.is_empty());
            }
        }
    }
    for px in [0., -1., 513., f64::INFINITY, f64::NAN] {
        assert_eq!(
            font.rasterize_rtl("א", px, &[SPACE], || false),
            Err(InvalidSize)
        );
    }
}

#[test]
fn bounds_each_component_even_without_ink() {
    let font = Font::bundled().unwrap();
    let draw = |run: &[PositionedGlyph]| font.rasterize_rtl("א", 512., run, || false);
    for value in [8191, 8192, 8193, -8191, -8192, -8193, i32::MIN, i32::MAX] {
        for entry in [
            PositionedGlyph {
                x_offset: value,
                ..SPACE
            },
            PositionedGlyph {
                y_offset: value,
                ..SPACE
            },
            glyph(3, 0, value),
        ] {
            if (-8192..=8192).contains(&value) {
                assert!(draw(&[entry]).is_ok());
            } else {
                assert_eq!(draw(&[entry]), Err(Limit));
            }
        }
    }
}

#[test]
fn bounds_the_displaced_origin_separately_from_the_final_advance() {
    let font = Font::bundled().unwrap();
    let draw = |run: &[PositionedGlyph]| font.rasterize_rtl("א", 512., run, || false);
    for sign in [-1, 1] {
        let mut run = vec![glyph(3, 0, sign * 8192); 1024];
        // A later step back within the limit cannot excuse a bad pen.
        run.extend([SPACE, glyph(3, 0, -sign)]);
        for delta in [-1, 0, 1] {
            run[1024] = glyph(3, 0, sign * delta);
            let advance = draw(&run);
            run[1024] = PositionedGlyph {
                x_offset: sign * delta,
                ..SPACE
            };
            let origin = draw(&run);
            if delta > 0 {
                assert_eq!(advance, Err(Limit));
                assert_eq!(origin, Err(Limit));
            } else {
                let edge = 4096 * 2048;
                assert_eq!(
                    advance.unwrap().advance,
                    f64::from(sign * (edge + delta - 1)) / 4.
                );
                assert_eq!(origin.unwrap().advance, f64::from(sign * (edge - 1)) / 4.);
            }
        }
    }
}

#[test]
fn charges_repeated_outlines_to_one_point_budget() {
    let font = Font::bundled().unwrap();
    // Each alef has 75 points. A adds 19 to reach 262,144 exactly.
    // Tiny coincident outlines keep the other raster budgets available.
    let mut run = vec![glyph(1280, 0, 0); 3495];
    let draw = |run: &[PositionedGlyph]| font.rasterize_rtl("א", 1., run, || false);
    assert!(draw(&run).is_ok());
    run.push(glyph(36, 0, 0));
    assert!(draw(&run).is_ok());
    run.push(glyph(1263, 0, 0));
    assert_eq!(draw(&run), Err(Limit));
}

#[test]
fn limits_the_whole_translated_mask_before_allocation() {
    let font = Font::bundled().unwrap();
    // Two 82 px rectangles, displaced vertically by 5 px, span 32 rows.
    // Blank advances put the far edge within one column of the area cap.
    for width in [131_071, 131_072, 131_073] {
        let mut run = vec![glyph(1263, 0, 0)];
        run.extend([glyph(3, 0, 8192); 63]);
        run.push(PositionedGlyph {
            x_offset: (width - 82) * 4 - 63 * 8192,
            y_offset: -20,
            ..glyph(1263, 0, 0)
        });
        let result = font.rasterize_rtl("אַ", 512., &run, || false);
        if width > 131_072 {
            assert_eq!(result, Err(Limit));
        } else {
            let mask = result.unwrap();
            assert_eq!((mask.width, mask.height), (width as usize, 32));
            assert_eq!(mask.alpha.len(), mask.width * mask.height);
        }
    }
}
