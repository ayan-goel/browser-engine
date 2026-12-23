use super::render;
use engine::layout::{Paint, Rect};

fn boxes(fragment: &str, width: f64) -> Vec<Rect> {
    // The trailing paragraph has no background and never appears here.
    render(fragment, width)
        .items
        .iter()
        .filter(|item| !matches!(item.paint, Paint::Text { .. }))
        .map(|item| item.bounds)
        .collect()
}

#[test]
fn reading_column_follows_the_viewport_until_its_maximum() {
    let page = "<div style='max-width:400px;margin:0 auto;padding:0 10px'>AB</div>";
    for (viewport, x, width) in [
        (200., 0., 200.),
        (420., 0., 420.),
        (421., 0.5, 420.),
        (620., 100., 420.),
    ] {
        let rect = boxes(page, viewport)[0];
        assert_eq!((rect.x, rect.width), (x, width), "viewport {viewport}");
    }
}

#[test]
fn limited_images_never_widen_their_measured_container() {
    // The preferred width stays natural. Only the minimum can compress.
    for container in [
        "<div style='float:left'>{}</div>",
        "<t><c>{}</c></t>",
        "<div style='display:flex'><b>{}</b></div>",
        "<div style='display:grid'>{}</div>",
        "<div style='float:left'><div style='display:grid'>{}</div></div>",
        "<div style='float:left'><div style='display:flex'><b>{}</b></div></div>",
    ] {
        for display in ["inline", "block"] {
            let image =
                format!("<img width=100 style='display:{display};max-width:100%;height:auto'>");
            let fragment = container.replace("{}", &image);
            for (viewport, expected) in [(300., 100.), (100., 100.), (60., 60.)] {
                let scene = render(&fragment, viewport);
                let image = scene
                    .items
                    .iter()
                    .find(|i| matches!(i.paint, Paint::Image { .. }))
                    .unwrap()
                    .bounds;
                assert_eq!(
                    (image.width, image.height),
                    (expected, expected / 2.),
                    "{fragment} at {viewport}"
                );
            }
        }
    }
}

// The iterative procedure in CSS Flexbox §9.7, kept independent of the
// sorted sweep. Each item is a basis, minimum and maximum.
fn freeze(items: &[(f64, f64, f64)], room: f64) -> Vec<f64> {
    let hold = |&(basis, min, max): &(f64, f64, f64)| basis.min(max).max(min);
    let mut used: Vec<_> = items.iter().map(hold).collect();
    if used.iter().sum::<f64>() <= room {
        return used;
    }
    let mut open: Vec<_> = (0..items.len())
        .filter(|&i| items[i].0 >= used[i] && items[i].0 > 0.)
        .collect();
    while !open.is_empty() {
        let fixed: f64 = (0..items.len())
            .filter(|i| !open.contains(i))
            .map(|i| used[i])
            .sum();
        let basis: f64 = open.iter().map(|&i| items[i].0).sum();
        let scale = ((room - fixed) / basis).clamp(0., 1.);
        let mut violation = 0.;
        for &i in &open {
            let target = items[i].0 * scale;
            used[i] = target.min(items[i].2).max(items[i].1);
            violation += used[i] - target;
        }
        if violation.abs() < 1e-9 {
            break;
        }
        open.retain(|&i| {
            let target = items[i].0 * scale;
            if violation > 0. {
                used[i] <= target
            } else {
                used[i] >= target
            }
        });
    }
    used
}

#[test]
fn mixed_flex_limits_match_repeated_freezing() {
    let mut seed = 7_u32;
    let mut next = |limit: u32| {
        // Fixed LCG constants make every failure reproducible.
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from((seed >> 8) % limit)
    };
    for round in 0..500 {
        let count = 1 + round % 7;
        let items: Vec<_> = (0..count)
            .map(|_| {
                let (basis, min) = (next(200), next(80));
                (basis, min, min.max(next(160)))
            })
            .collect();
        let room = next(500) + 1.;
        let html: String = items
            .iter()
            .map(|(basis, min, max)| {
                format!(
                    "<b style='height:1px;width:{basis}px;min-width:{min}px;max-width:{max}px'></b>"
                )
            })
            .collect();
        let row = format!("<main style='display:flex;width:{room}px'>{html}</main>");
        let expected: Vec<_> = freeze(&items, room)
            .into_iter()
            .filter(|w| *w > 0.)
            .collect();
        let actual = boxes(&row, 300.);
        assert_eq!(actual.len(), expected.len(), "{items:?} in {room}");
        for (rect, width) in actual.iter().zip(expected) {
            assert!(
                (rect.width - width).abs() < 1e-6,
                "{items:?} in {room}: {} not {width}",
                rect.width
            );
        }
    }
}

#[test]
fn unlimited_boxes_match_the_initial_keywords_exactly() {
    // A present but absent limit must not perturb any formatter.
    let page = |style: &str| {
        format!(
            "<div style='float:left;{style}'>AB CD</div><t style='{style}'><c style='{style}'>A</c></t>\
             <div style='display:flex;{style}'><b style='{style}'>A</b><img style='{style}'></div>\
             <div style='display:grid;{style}'><b style='{style}'>A</b></div><input style='{style}'>"
        )
    };
    let absent = "min-width:auto;max-width:none;min-height:auto;max-height:none";
    for width in [0., 17.5, 300.] {
        assert!(render(&page(absent), width) == render(&page(""), width));
    }
}

#[test]
fn nested_limits_survive_the_document_depth_limit() {
    let page = |n: usize| {
        format!(
            "{}AB{}",
            "<div style='max-width:90%;min-height:1px'>".repeat(n),
            "</div>".repeat(n)
        )
    };
    for depth in [1, 100, 240] {
        let rect = boxes(&page(depth), 300.)[0];
        assert_eq!(rect.width, 300. * 0.9);
        assert_eq!(rect.height, 20.);
    }
}
