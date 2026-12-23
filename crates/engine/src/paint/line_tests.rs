use super::{tests::viewport, *};
use crate::{css, html, styled};

#[test]
fn exact_joins_match_positioning_on_all_faces() {
    let painter = Painter::new().unwrap();
    let measure = painter.line_measure();
    // Keep one inline key plus fixed metadata. The control catches extra
    // buffers in the callback, independent of how long the input becomes.
    assert!(std::mem::size_of_val(&measure) <= 4096 + 128);
    let prefix = "Wi A To. ".repeat(5);
    for size in [13.7, 0.125, 512.] {
        for face in 0..8 {
            let font = Font {
                size,
                bold: face & 1 != 0,
                italic: face & 2 != 0,
                mono: face & 4 != 0,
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
    let prefix = std::cell::RefCell::new(crate::font::Prefix::new(&painter.faces));
    let scene = styled::layout(&doc, &styles, 2048., &|s, font| {
        requested.set(requested.get() + s.len());
        prefix
            .borrow_mut()
            .measure(text::index(font), s, font.size)
            .unwrap_or(f64::INFINITY)
    });
    assert_eq!(scene.runs.len(), 2);
    // Each accepted byte is one scalar. Count the arguments to the actual
    // font loops separately from comparisons and the rejected 4,097-byte join.
    let reused = prefix.borrow().reused;
    assert_eq!(reused, 16_768_033);
    assert_eq!(requested.get(), 16_789_502);
    assert_eq!(requested.get() - reused - 4097, 17_372);
}
