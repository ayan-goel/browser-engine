use super::*;

#[test]
fn mask_offsets_retain_bearings_fractional_advance_and_descenders() {
    let font = Font::bundled().unwrap();
    let a = font.rasterize("A", 32.).unwrap();
    assert_eq!((a.left, a.top, a.width, a.height), (0, -22, 23, 22));
    assert_eq!(a.advance, 1479. / 64.);
    let run = font.rasterize(" AVQ", 32.).unwrap();
    // The space–A kern pair removes 113 units before the 20-unit bearing.
    assert_eq!(run.left, 6);
    assert_eq!(run.top, -22);
    assert_eq!(run.height, 28);
    assert_eq!(run.advance, font.measure(" AVQ", 32.).unwrap());
    assert_eq!(run.alpha.len(), run.width * run.height);
    let j = font.rasterize("j", 32.).unwrap();
    assert!(j.left < 0 && j.top + j.height as i32 > 0);
}

#[test]
fn keeps_spaces_and_accents_and_draws_a_visible_fallback() {
    let font = Font::bundled().unwrap();
    for (text, width) in [("", 0.), ("  ", 8.)] {
        let mask = font.rasterize(text, 16.).unwrap();
        assert_eq!(mask.advance, width);
        assert!(mask.alpha.is_empty());
    }
    let plain = font.rasterize("e", 32.).unwrap();
    let composed = font.rasterize("é", 32.).unwrap();
    assert_eq!(composed, font.rasterize("e\u{301}", 32.).unwrap());
    assert!(composed.top < plain.top);
    assert!(composed.alpha[..composed.width * 6].iter().any(|&a| a > 0));
    let missing = font.rasterize("😀", 19.).unwrap();
    assert_eq!(missing, font.rasterize("□", 19.).unwrap());
    assert!(missing.alpha.iter().any(|&a| a > 0));
}

#[test]
fn preserves_a_quadratic_counter_and_antialiased_edges() {
    let font = Font::bundled().unwrap();
    let mask = font.rasterize("O", 64.).unwrap();
    let row = mask.height / 2 * mask.width;
    assert_eq!(mask.alpha[row + mask.width / 2], 0);
    assert_eq!(mask.alpha[row + 3], 255);
    assert_eq!(mask.alpha[0], 0);
    assert!(mask.alpha.iter().any(|&a| a > 0 && a < 255));
    assert_eq!(mask, font.rasterize("O", 64.).unwrap());
}

#[test]
fn rejects_large_masks_and_discards_cancelled_runs() {
    let font = Font::bundled().unwrap();
    assert_eq!(
        font.rasterize(&"W".repeat(100), 512.),
        Err(FontError::Limit)
    );
    let mut calls = 0;
    let cancelled = font.rasterize_with_cancel("Alphabet", 18., || {
        calls += 1;
        calls > 3
    });
    assert_eq!(cancelled, Err(FontError::Cancelled));
    assert!(font.rasterize("Alphabet", 18.).is_ok());
}

#[test]
fn a_quadratic_arch_covers_ten_of_sixteen_samples_per_pixel() {
    use curve::Pixel;
    // In device space the curve is y = (x - 1)^2, closed along y = 1.
    // The four columns in the first pixel cover 1, 2, 3 and 4 sample centers.
    let contour = [
        Point {
            x: 0.,
            y: 0.,
            on_curve: true,
        },
        Point {
            x: 1.,
            y: 2.,
            on_curve: false,
        },
        Point {
            x: 2.,
            y: 0.,
            on_curve: true,
        },
    ];
    let mut samples = [0u16; 2];
    let mut scan = scan::Scanner::default();
    curve::flatten(&contour, Pixel { x: 0., y: 1. }, 1., &mut |a, b| {
        scan.line(a, b)
    })
    .unwrap();
    let spans = scan.spans().unwrap();
    scan.fill(&spans, 0., 0, &mut samples, 2).unwrap();
    assert_eq!(samples.map(u16::count_ones), [10, 10]);
}

#[test]
fn implied_midpoints_match_explicit_ones_across_contour_closure() {
    use curve::Pixel;
    let point = |x, y, on_curve| Point { x, y, on_curve };
    let implicit = [
        point(0., 0., false),
        point(4., 0., false),
        point(4., 4., false),
        point(0., 4., false),
    ];
    let explicit = [
        point(0., 2., true),
        implicit[0],
        point(2., 0., true),
        implicit[1],
        point(4., 2., true),
        implicit[2],
        point(2., 4., true),
        implicit[3],
    ];
    let render = |contour: &[Point]| {
        let mut samples = [0u16; 16];
        let mut scan = scan::Scanner::default();
        curve::flatten(contour, Pixel { x: 0., y: 4. }, 1., &mut |a, b| {
            scan.line(a, b)
        })
        .unwrap();
        let spans = scan.spans().unwrap();
        scan.fill(&spans, 0., 0, &mut samples, 4).unwrap();
        samples
    };
    assert_eq!(render(&implicit), render(&explicit));
    assert_eq!(render(&implicit)[5], u16::MAX);
}

#[test]
fn every_printable_latin_one_character_can_be_painted_in_a_run() {
    let font = Font::bundled().unwrap();
    let text: String = (' '..='~').chain('¡'..='ÿ').collect();
    // A soft hyphen shows only where a line breaks at it, which none does.
    let text = text.replace('\u{ad}', "");
    for px in [9., 17.25, 48., 96.] {
        let mask = font.rasterize(&text, px).unwrap();
        assert_eq!(mask.advance, font.measure(&text, px).unwrap());
        assert!(mask.alpha.contains(&255));
    }
}

#[test]
fn an_uncomposed_circumflex_stays_over_its_base() {
    let font = Font::bundled().unwrap();
    let run = font.shape("q\u{302}", 32.).unwrap();
    // The pinned combining circumflex has symmetric bounds around x=0.
    assert_eq!(run.glyphs[1].x, run.advance / 2.);
    assert_eq!(
        font.rasterize("q\u{302}", 32.).unwrap().width,
        font.rasterize("q", 32.).unwrap().width
    );
}
