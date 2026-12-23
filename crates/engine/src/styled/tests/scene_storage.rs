use super::*;
use crate::image::Images;
use crate::paint::{PaintError, Painter, View};

#[test]
fn shifted_clips_follow_fixed_and_scrolling_descendants_after_float_placement() {
    // The right float translates both origins. The first absolute link
    // inherits its parent's fixed attachment. The second remains in flow
    // coordinates, above that parent in source order.
    let html = "<body style='margin:0'><div style='height:8px'></div>\
        <div style='float:right;width:40px;height:40px;padding:2px'>\
        <b style='position:fixed;width:32px;height:20px;background:green'>\
        <a href=f style='position:absolute;width:24px;height:20px;background:blue'></a></b>\
        <a href=d style='position:absolute;width:24px;height:20px;background:red'></a></div>\
        <div style='height:80px'></div>";
    for width in [320, 1024] {
        let mut scene = render(html, f64::from(width));
        // A second parse has fresh document handles. Neither scene may
        // retain the other document's provisional ownership data.
        assert_eq!(scene, render(html, f64::from(width)));
        assert_eq!(scene.links, ["f", "d"]);
        let left = width - 42;
        for link in 0..2 {
            let item = scene
                .items
                .iter_mut()
                .find(|i| i.link == Some(link))
                .unwrap();
            assert_eq!((item.bounds.x, item.bounds.y), (f64::from(left), 10.));
            // The fixture layout emits no CSS clips. Give the actual
            // display items unequal clips to expose a wrong attachment.
            item.clip = Some(Rect {
                x: f64::from(left + 2),
                y: if link == 0 { 12. } else { 14. },
                width: 18.,
                height: 10.,
            });
        }
        assert_eq!(scene.link_scroll_target(0), None);
        assert_eq!(scene.link_scroll_target(1), scene.link_bounds(1));
        let mut painter = Painter::new().unwrap();
        let images = Images::default();
        for scroll in [0., 5.5, 40., 0.] {
            let view = View {
                width: usize::try_from(width * 2).unwrap(),
                height: 72,
                scale: 2.,
                scroll,
                focus: None,
            };
            let mut visits = 0;
            assert_eq!(
                painter.render_with_cancel(&scene, &images, view, || {
                    visits += 1;
                    visits == 3
                }),
                Err(PaintError::Cancelled)
            );
            let frame = painter.render(&scene, &images, view).unwrap();
            assert!(
                frame
                    == Painter::new()
                        .unwrap()
                        .render(&scene, &images, view)
                        .unwrap()
            );
            for row in 0..72 {
                let y = (f64::from(row) + 0.5) / 2.;
                for col in 0..64 {
                    let x = (f64::from(col) + 0.5) / 2.;
                    let inside = (2.0..20.).contains(&x);
                    let (hit, color) = if inside && (14.0..24.).contains(&(y + scroll)) {
                        (Some(1), [255, 0, 0, 255])
                    } else if inside && (12.0..22.).contains(&y) {
                        (Some(0), [0, 0, 255, 255])
                    } else if (10.0..30.).contains(&y) {
                        (None, [0, 128, 0, 255])
                    } else {
                        (None, [255; 4])
                    };
                    let offset = 4 * usize::try_from(row * width * 2 + left * 2 + col).unwrap();
                    assert_eq!(&frame[offset..offset + 4], &color, "{x} {y} {scroll}");
                    assert_eq!(scene.hit_test_scrolled(f64::from(left) + x, y, scroll), hit);
                }
            }
        }
    }
}

#[test]
fn only_fixed_output_keeps_placement_data() {
    use crate::layout::Placement;
    for style in ["", "float:left", "position:absolute", "position:fixed"] {
        let page = format!(
            "<body style='margin:0'><div style='display:inline-block'>\
             <a href=x style='width:20px;height:10px;background:red;{style}'></a></div>"
        );
        let scene = render(&page, 120.);
        if style == "position:fixed" {
            let Placement::Fixed(ranges) = scene.placement else {
                panic!("missing fixed attachment");
            };
            assert_eq!(ranges.len(), 1);
            assert_eq!(ranges[0], 0..scene.items.len());
        } else {
            assert!(matches!(scene.placement, Placement::Empty));
        }
    }
}
