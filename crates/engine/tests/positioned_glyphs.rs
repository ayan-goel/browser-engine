#[path = "positioned_glyphs/limits.rs"]
mod limits;

use engine::font::{Font, FontError::*, PositionedGlyph};

const SPACE: PositionedGlyph = PositionedGlyph {
    id: 3,
    cluster: 0,
    x_offset: 0,
    y_offset: 0,
    x_advance: 0,
};

fn glyph(id: u32, cluster: u32, x_advance: i32) -> PositionedGlyph {
    PositionedGlyph {
        id,
        cluster,
        x_advance,
        ..SPACE
    }
}

#[test]
fn keeps_visual_order_and_repeated_mark_clusters_without_repositioning() {
    let font = Font::bundled().unwrap();
    // The authored bet advance places alef at 16 px. Its zero-advance
    // patah shares cluster zero and sits 10 px to the right of that pen.
    let mark = PositionedGlyph {
        x_offset: 640,
        ..glyph(1263, 0, 0)
    };
    let run = [glyph(1281, 4, 1024), mark, glyph(1280, 0, 1229)];
    let mask = font.rasterize_rtl("אַב", 32., &run, || false).unwrap();
    assert_eq!(mask.advance, 2253. / 64.);
    assert_eq!(
        (mask.left, mask.top, mask.width, mask.height),
        (0, -19, 35, 23)
    );
    let mut expected = vec![0; 35 * 23];
    for (text, x) in [("ב", 0), ("א", 16), ("\u{5b7}", 26)] {
        let ink = font.rasterize(text, 32.).unwrap();
        for (y, row) in ink.alpha.chunks(ink.width).enumerate() {
            let start = (ink.top + 19) as usize * 35 + y * 35 + (x + ink.left) as usize;
            expected[start..start + row.len()].copy_from_slice(row);
        }
    }
    assert_eq!(mask.alpha, expected);
}

#[test]
fn resolves_fractional_offsets_before_sampling_and_unions_overlaps() {
    let font = Font::bundled().unwrap();
    // Glyph 1263 is a rectangle. At 64 units/px these offsets give
    // x = [-2.875, 2.25), y = [1.5, 3.15625), or 21 by 7 samples.
    let mark = PositionedGlyph {
        x_offset: -20,
        y_offset: 29,
        ..glyph(1263, 0, 0)
    };
    let draw = |marks: &[PositionedGlyph]| font.rasterize_rtl("אַ", 32., marks, || false).unwrap();
    let mask = draw(&[mark]);
    assert_eq!(
        (mask.left, mask.top, mask.width, mask.height),
        (-3, 1, 6, 3)
    );
    assert_eq!(
        mask.alpha,
        [
            128, 128, 128, 128, 128, 32, 255, 255, 255, 255, 255, 64, 64, 64, 64, 64, 64, 16,
        ]
    );
    assert_eq!(draw(&[mark, mark]), mask);
    let below = PositionedGlyph {
        y_offset: -35,
        ..mark
    };
    assert_eq!(draw(&[below]).top, 2);
    assert_eq!(draw(&[below]).alpha, mask.alpha);
}

#[test]
fn honors_signed_pen_steps_and_preserves_the_latin_pair() {
    let font = Font::bundled().unwrap();
    let latin = font.rasterize("AV", 16.).unwrap();
    assert_eq!(latin.advance, 2694. / 128.);
    let pair = [glyph(36, 2, 1215), glyph(57, 0, 1479)];
    let mask = font.rasterize_rtl("אב", 16., &pair, || false).unwrap();
    assert_eq!(mask, latin);
    let back = [glyph(3, 2, -128), glyph(36, 0, 0)];
    let moved = font.rasterize_rtl("אב", 16., &back, || false).unwrap();
    assert_eq!((moved.left, moved.advance), (-1, -1.));
    assert_eq!(moved.alpha, font.rasterize("A", 16.).unwrap().alpha);
}

#[test]
fn cancellation_discards_the_run_and_allows_fresh_work() {
    let font = Font::bundled().unwrap();
    let run = [glyph(1281, 2, 987), glyph(1280, 0, 1229)];
    let draw = |stop| {
        // Stop once at each checkpoint, including after a glyph has
        // contributed ink. No wall-clock timing enters the comparison.
        let mut calls = 0;
        let result = font.rasterize_rtl("אב", 16., &run, || {
            calls += 1;
            calls == stop
        });
        (calls, result)
    };
    let (count, mask) = draw(0);
    assert!(count >= 6 && mask.is_ok());
    for stop in 1..=count {
        assert_eq!(draw(stop), (stop, Err(Cancelled)));
    }
    assert_eq!(draw(0).1, mask);
}
