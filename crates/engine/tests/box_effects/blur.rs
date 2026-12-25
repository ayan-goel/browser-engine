//! Numeric checks of blurred shadows. These add no observations.
use super::{WIDTH, pixels, render, view};
use engine::{image::Images, layout::Paint, paint::*};

fn layers(page: &str) -> usize {
    let scene = render(page);
    let shadows = scene.items.iter();
    shadows
        .filter(|item| matches!(item.paint, Paint::Shadow { .. }))
        .count()
}

/// Density of three unit box filters.
fn density(t: f64) -> f64 {
    match t.abs() {
        t if t < 0.5 => 0.75 - t * t,
        t if t < 1.5 => 0.5 * (1.5 - t) * (1.5 - t),
        _ => 0.,
    }
}

#[test]
fn blurred_corners_match_direct_integration() {
    // A 24 × 20 box at (18, 16) with 8 px corners and a 9 px blur. The white
    // box hides nothing the painter leaves out, since it paints no shadow.
    let scene = render(
        "<b style='background:none;margin:16px 0 0 18px;width:24px;height:20px;\
         border-radius:8px;box-shadow:3px 2px 9px 1px black'></b>",
    );
    let image = pixels(&scene);
    let (left, top, right, bottom, radius) = (20., 17., 46., 39., 9.);
    let inside = |x: f64, y: f64| {
        let dx = (left + radius - x).max(x - right + radius).max(0.);
        let dy = (top + radius - y).max(y - bottom + radius).max(0.);
        x > left && x < right && y > top && y < bottom && dx * dx + dy * dy <= radius * radius
    };
    let step = 0.25;
    let taps: Vec<(f64, f64)> = (-54..54)
        .map(|n| (f64::from(n) + 0.5) * step)
        .map(|d| (d, density(d / 9.) * step / 9.))
        .collect();
    let mut checked = 0;
    for (x, y) in (0..64).flat_map(|x| (0..56).map(move |y| (x, y))) {
        let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
        if cx > 17. && cx < 43. && cy > 15. && cy < 37. {
            continue;
        }
        let mut cover = 0.;
        for (dy, v) in &taps {
            let row = taps.iter().filter(|(dx, _)| inside(cx + dx, cy + dy));
            cover += v * row.map(|(_, h)| h).sum::<f64>();
        }
        let expected = 255. * (1. - cover);
        let actual = f64::from(image[4 * (y * WIDTH + x)]);
        assert!(
            (actual - expected).abs() <= 2.,
            "({x},{y}) {actual} {expected}"
        );
        checked += 1;
    }
    assert!(checked > 2_500);
}

#[test]
fn blur_reaches_one_and_a_half_lengths_and_joins_across_windows() {
    let scene = render(
        "<b style='margin:40px 0 0 40px;border-radius:12px;opacity:.7;\
         box-shadow:0 6px 20px -2px #0a0c,0 1px 3px red'></b>",
    );
    let image = pixels(&scene);
    let row = |y: usize| &image[4 * y * WIDTH..4 * (y + 1) * WIDTH];
    // Edges at 48 and 64, moved out by 30.
    assert!(row(17).iter().all(|&c| c == 255));
    assert!(row(94).iter().all(|&c| c == 255));
    assert!(row(23).iter().any(|&c| c != 255));
    // The casting box is symmetric about x = 60.
    for y in 0..100 {
        for x in 0..60 {
            let mirror = 119 - x;
            assert_eq!(row(y)[4 * x..4 * x + 4], row(y)[4 * mirror..4 * mirror + 4]);
        }
    }
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let whole = painter.render(&scene, &images, view(2., 0.)).unwrap();
    let mut joined = Vec::new();
    for top in (0..240).step_by(7) {
        let mut band = view(2., 0.);
        band.height = 7.min(240 - top);
        joined.extend(painter.render_window(&scene, &images, band, top).unwrap());
    }
    assert!(whole == joined);
    let mut polls = 0;
    let stop = painter.render_with_cancel(&scene, &images, view(2., 0.), || {
        polls += 1;
        polls > 20
    });
    assert_eq!(stop, Err(PaintError::Cancelled));
}

#[test]
fn unsupported_lists_leave_the_earlier_declaration() {
    for (value, count) in [
        ("1px 1px", 1),
        ("0 0", 1),
        ("red 1px 1px 2px 3px", 1),
        ("1px 1px #0000", 0),
        ("0 0 #0000,1px 1px red", 1),
        ("none", 0),
        ("initial", 0),
        ("inherit", 3),
        ("var(--card)", 1),
        ("inset 1px 1px red", 2),
        ("1px 1px red inset", 2),
        ("1px", 2),
        ("1px 1px -1px", 2),
        ("1px 1px 1px 1px 1px", 2),
        ("1px red 1px", 2),
        ("1px 1px red red", 2),
        ("10% 1px", 2),
        ("1px 1px,", 2),
        ("1px 1px,none", 2),
        ("1 1px", 2),
        ("", 2),
    ] {
        let page = format!(
            "<div style='--card:1px 2px 3px rgb(0 0 0 / 10%);box-shadow:1px 1px,2px 2px,3px 3px'>\
             <b style='box-shadow:4px 4px,5px 5px;box-shadow:{value}'></b></div>"
        );
        assert_eq!(layers(&page), 3 + count, "{value}");
    }
    let list = |n: usize| {
        let arms = vec!["1px 1px"; n].join(",");
        layers(&format!("<b style='box-shadow:0 0;box-shadow:{arms}'></b>"))
    };
    assert_eq!([list(7), list(8), list(9)], [7, 8, 1]);
}

#[test]
fn blur_clamps_and_its_work_is_refused_before_painting() {
    let page = |blur: u32, n: usize| {
        let arms = vec![format!("0 0 {blur}px black"); 8].join(",");
        let card = format!(
            "<b style='margin:20px 0 -100px 20px;width:120px;height:80px;background:none;\
             border-radius:40px;box-shadow:{arms}'></b>"
        );
        render(&card.repeat(n))
    };
    assert!(pixels(&page(128, 1)) == pixels(&page(5000, 1)));
    let mut painter = Painter::new().unwrap();
    let mut paint = |n, scroll| {
        let mut polls = 0;
        let result =
            painter.render_with_cancel(&page(100, n), &Images::default(), view(1., scroll), || {
                polls += 1;
                false
            });
        (result.map(|_| ()), polls)
    };
    assert_eq!(paint(2, 0.).0, Ok(()));
    let (refused, polls) = paint(3, 0.);
    assert_eq!(refused, Err(PaintError::Limit));
    // Each painted layer polls once and then once per row. The refused one
    // stops after its first poll.
    assert_eq!((polls - 2) % 121, 0, "{polls}");
    assert_eq!(paint(5, 2_000.).0, Ok(()));
    assert_eq!(paint(2, 0.).0, Ok(()));
}
