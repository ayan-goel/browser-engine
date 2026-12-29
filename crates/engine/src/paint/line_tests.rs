use super::{tests::viewport, *};
use crate::{css, html, layout::Typeface, styled};
fn family(index: usize) -> Typeface {
    [Typeface::Serif, Typeface::Mono, Typeface::Sans][index / 4]
}

#[test]
fn exact_joins_match_positioning_on_all_faces() {
    let painter = Painter::new().unwrap();
    let measure = painter.line_measure();
    // Keep one inline key plus fixed metadata. The control catches extra
    // buffers in the callback, independent of how long the input becomes.
    assert!(std::mem::size_of_val(&measure) <= 4096 + 128);
    let prefix = "Wi A To. ".repeat(5);
    for size in [13.7, 0.125, 512.] {
        for face in 0..12 {
            let font = Font {
                size,
                bold: face & 1 != 0,
                italic: face & 2 != 0,
                face: family(face),
            };
            // Repeat the same key across faces and scales. Include both sides of
            // a kern pair, a split composed letter and a fallback in an extension.
            for suffix in [
                "",
                "A",
                "AV",
                "A ",
                "A T",
                "A To",
                "é",
                "éA",
                "éA\u{301}",
                "😀",
            ] {
                let text = format!("{prefix}{suffix}");
                let expected = painter.faces[face].shape(&text, size).unwrap().advance;
                assert_eq!(measure(&text, font).to_bits(), expected.to_bits());
            }
        }
    }
}

#[test]
fn limits_apply_to_the_complete_key_and_each_scale() {
    let painter = Painter::new().unwrap();
    let measure = painter.line_measure();
    for ch in ["A", "é", "😀"] {
        for count in [31, 32, 33, 4095, 4096, 4097, 1 << 18] {
            let text = ch.repeat(count);
            for size in [16., 0., -1., f64::INFINITY, f64::NAN, 512., 513., 13.7] {
                let font = Font {
                    size,
                    ..Font::default()
                };
                assert_eq!(measure(&text, font), painter.measure(&text, font));
            }
        }
    }
}

#[test]
fn failed_joins_wrap_or_fail_paint_and_cancellation_discards_the_frame() {
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let view = viewport(320, 100);
    for count in [4095, 4096, 4097, 1 << 18, 128] {
        let first = "i".repeat(count);
        let source = format!("<body style='margin:0;font-size:1px'><a href=x>{first} AV To</a>");
        let doc = html::parse([source.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| None);
        let scene = styled::layout(&doc, &styles, 2048., &painter.line_measure());
        let reference = styled::layout(&doc, &styles, 2048., &|s, f| painter.measure(s, f));
        assert!(scene == reference);
        if count > 4096 {
            assert_eq!(
                painter.render(&scene, &images, view).unwrap_err(),
                PaintError::InvalidGeometry
            );
            continue;
        }
        if count > 128 {
            assert_eq!(scene.runs[0].text, first);
            assert_eq!(scene.runs[1].text, "AV To");
        }
        // Cancel on a cold raster miss, then require an exact retry with this painter.
        let mut checks = 0;
        let stopped = painter.render_with_cancel(&scene, &images, view, || {
            checks += 1;
            checks == 4
        });
        assert_eq!(stopped.unwrap_err(), PaintError::Cancelled);
        let expected = Painter::new()
            .unwrap()
            .render(&reference, &images, view)
            .unwrap();
        assert!(painter.render(&scene, &images, view).unwrap() == expected);
    }
}

#[test]
fn a_long_join_only_revisits_the_prefix_to_check_equality() {
    use std::cell::Cell;

    let painter = Painter::new().unwrap();
    let source = format!("<body style='margin:0;font-size:1px'>{}", "i ".repeat(4096));
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let requested = Cell::new(0);
    let prefix = crate::font::Prefix::new(&painter.faces);
    let scene = styled::layout(&doc, &styles, 2048., &|s, font| {
        requested.set(requested.get() + s.len());
        prefix
            .measure(text::index(font), s, font.size)
            .unwrap_or(f64::INFINITY)
    });
    assert_eq!(scene.runs.len(), 2);
    // Each accepted byte is one scalar. Count the arguments to the actual
    // font loops separately from comparisons and the rejected 4,097-byte join.
    let reused = prefix.reused.get();
    // Both runs now reuse the extra prefixes of lengths 8 through 31.
    assert_eq!(reused, 16_768_033 + 2 * (8..32).sum::<usize>());
    assert_eq!(requested.get(), 16_789_502);
    assert_eq!(requested.get() - reused - 4097, 16_436);
}

#[test]
fn positioned_and_short_prefixes_skip_only_proven_bytes() {
    let painter = Painter::new().unwrap();
    for head in [
        "A To AVA",
        "e\u{301} 😀q\u{304}A",
        "\u{300}\u{301} 😀AV",
        "AV \t □😀A",
    ] {
        let prefix = crate::font::Prefix::new(&painter.faces);
        prefix.measure(0, head, 512.).unwrap();
        // Unrelated one-letter runs and invalid sizes must not evict a usable join.
        prefix.measure(1, "x", 12.).unwrap();
        prefix.measure(1, "uninterrupted", 12.).unwrap();
        assert!(prefix.measure(0, "some other text", f64::NAN).is_err());
        let joined = format!("{head}V e\u{301}😀");
        let expected = painter.faces[0].shape(&joined, 13.7).unwrap().advance;
        assert_eq!(prefix.measure(0, &joined, 13.7), Ok(expected));
        assert_eq!(prefix.reused.get(), head.len(), "{head:?}");
    }
}

#[test]
fn every_scalar_split_matches_full_shaping_even_after_an_in_place_edit() {
    let painter = Painter::new().unwrap();
    let measure = painter.line_measure();
    let sample = "e\u{301}😀 AVA\u{308}\u{301}To q\u{300}\u{304} 😀\u{36f}AV";
    for face in 0..12 {
        let font = Font {
            size: 17.3,
            bold: face & 1 != 0,
            italic: face & 2 != 0,
            face: family(face),
        };
        let check = |text: &str| {
            let expected = painter.faces[face].shape(text, font.size).unwrap().advance;
            assert_eq!(measure(text, font).to_bits(), expected.to_bits());
        };
        let mut buffer = sample.to_owned();
        for end in sample.char_indices().map(|(i, _)| i).chain([sample.len()]) {
            check(&buffer[..end]);
            check(&buffer);
            // Reuse the allocation and length but change the initial cluster.
            buffer.replace_range(..1, "W");
            check(&buffer);
            buffer.replace_range(..1, "e");
        }
    }
}

#[test]
fn short_words_and_printable_joins_keep_boundary_kerning() {
    let painter = Painter::new().unwrap();
    let measure = painter.line_measure();
    for (index, face) in painter.faces.iter().enumerate() {
        let font = Font {
            size: 13.7,
            bold: index & 1 != 0,
            italic: index & 2 != 0,
            face: family(index),
        };
        // Repeat a short join immediately after a positioned mark, a fallback,
        // and a non-ASCII base. None guarantees a printable left slot.
        for head in [
            "A Very A",
            "A Very é",
            "A Very 😀",
            "A Very A\u{304}",
            "A Very \t",
        ] {
            for suffix in [
                "",
                "V",
                "V ",
                "V a",
                "V a\u{301}",
                "V a\u{301}T",
                "V a\u{301}To",
            ] {
                let text = format!("{head}{suffix}");
                for run in [" ", "To", text.as_str()] {
                    assert_eq!(
                        measure(run, font),
                        face.shape(run, font.size).unwrap().advance
                    );
                }
            }
        }
    }
}
