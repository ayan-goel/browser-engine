use super::*;

#[test]
fn image_content_ratio_uses_only_declared_axes_and_respects_attribute_fallbacks() {
    for (attributes, css, expected) in [
        ("", "display:block;width:60px", [5, 5, 50, 25]),
        ("", "display:inline-block;height:30px", [5, 5, 40, 20]),
        ("", "display:inline", [5, 5, 40, 20]),
        (
            "width=70 height=28",
            "display:block;width:50%",
            [5, 5, 150, 18],
        ),
    ] {
        let page = format!(
            "<body style='margin:0;line-height:0'><img {attributes} style='box-sizing:border-box;\
             border:2px solid black;padding:3px;{css}'>"
        );
        assert_eq!(
            bounds(&draw(&page, 320., true), IMAGE),
            expected.map(f64::from),
            "{css}"
        );
    }
}

#[test]
fn resizing_reuses_styles_and_cancelled_paint_leaves_no_stale_hit_or_pixel() {
    use engine::image::Images;
    use engine::paint::{PaintError, Painter, View};

    let html = "<body style='margin:0'><a href=panel style='display:block;width:50%;height:40px;\
        box-sizing:border-box;padding:2px calc(5% - 4px);border:2px solid black;background:blue'>\
        <div style='width:100%;height:100%;background:red'></div></a>";
    let doc = html::parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for (width, inset) in [(320, 14.), (1024, 49.2), (320, 14.)] {
        let scene = styled::layout(&doc, &styles, width as f64, &|_, _| unreachable!());
        let inner = bounds(&scene, RED);
        assert_eq!([inner[0], inner[1], inner[3]], [inset, 4., 32.]);
        assert_eq!(inner[2], width as f64 / 2. - inset - inset);
        let view = View {
            width,
            height: 48,
            scale: 1.,
            scroll: 0.,
            focus: None,
        };
        // Interrupt paint after it begins, then inspect all four color zones.
        let mut visits = 0;
        assert_eq!(
            painter.render_with_cancel(&scene, &images, view, || {
                visits += 1;
                visits == 4
            }),
            Err(PaintError::Cancelled)
        );
        let rgba = painter.render(&scene, &images, view).unwrap();
        for (x, color) in [
            (0, [0, 0, 0, 255]),
            (2, [0, 0, 255, 255]),
            (width / 4, [255, 0, 0, 255]),
            (width / 2 - 1, [0, 0, 0, 255]),
            (width / 2, [255; 4]),
        ] {
            let at = 4 * (10 * width + x);
            assert_eq!(&rgba[at..at + 4], color);
            assert_eq!(scene.hit_test(x as f64, 10.), (x < width / 2).then_some(0));
        }
    }
}

#[test]
fn intrinsic_containers_use_the_decorated_contribution_once() {
    for (container, child) in [
        ("inline-flex", "block"),
        ("inline-grid", "block"),
        ("inline-table", "table-cell"),
        ("inline-block", "table"),
    ] {
        let html = format!(
            "<body style='margin:0;line-height:0'><span style='display:{container};background:red'>\
             <i style='display:{child};width:70px;height:20px;box-sizing:border-box;\
             border:2px solid;padding:3px'></i></span>"
        );
        assert_eq!(
            bounds(&draw(&html, 320., false), RED),
            [0., 0., 70., 20.],
            "{container}"
        );
    }
}

#[test]
fn zero_content_keeps_only_decoration_after_image_arrival() {
    let html = "<body style='margin:0'><img style='display:block;width:2px;height:6px;\
        box-sizing:border-box;background:red;padding:3px;border:1px solid'>";
    let pending = draw(html, 320., false);
    let ready = draw(html, 320., true);
    assert_eq!(bounds(&pending, RED), [0., 0., 8., 8.]);
    assert_eq!(pending, ready);
    assert!(!ready.items.iter().any(|item| item.paint == IMAGE));
}

#[test]
fn direct_image_items_keep_content_inside_the_allocated_border_box() {
    for display in ["flex", "grid"] {
        let html = format!(
            "<body style='margin:0'><main style='display:{display};box-sizing:border-box;\
             width:220px;height:80px;padding:10px'><img style='width:50%;height:30px;\
             box-sizing:border-box;padding:3px;border:2px solid'></main>"
        );
        let scene = draw(&html, 320., true);
        assert_eq!(bounds(&scene, IMAGE), [15., 15., 90., 20.], "{display}");
    }
}

#[test]
fn caption_does_not_change_the_width_basis_for_vertical_table_padding() {
    let html = "<body style='margin:0'><div style='display:table;box-sizing:border-box;\
        width:100px;height:48px;background:red;padding:5% 0'>\
        <div style='display:table-caption;height:12px'></div>\
        <div style='display:table-cell;height:8px'></div></div>";
    // The table's 16 px vertical insets depend on the 320 px parent.
    // Applying 5% to the narrower wrapper would inflate the height.
    assert_eq!(bounds(&draw(html, 320., false), RED), [0., 12., 100., 48.]);
}
