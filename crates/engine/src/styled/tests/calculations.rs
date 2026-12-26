use super::*;

#[test]
fn reflow_resolves_signed_and_clamped_edges_against_parent_content_width() {
    let source = "<body style='margin:0'><main style='width:50%'>
        <div style='margin-left:calc(12.5% - 24px);padding:calc(25% - 50px) calc(5px + 25%);
        background:red;line-height:20px'>x</div></main>";
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    // Reuse one computed map across the zero crossing to catch early clamping.
    for (width, left, top, inset) in [(320., -4., 0., 45.), (1024., 40., 78., 133.)] {
        let scene = layout(&doc, &styles, width, &|_, _| 10.);
        let rect = scene.items[0].bounds;
        assert_eq!(rect.x, left);
        assert_eq!(rect.width, width / 2. - rect.x);
        assert_eq!(rect.height, 20. + top * 2.);
        assert_eq!((scene.runs[0].x, scene.runs[0].y), (rect.x + inset, top));
    }
}

#[test]
fn inline_edges_affect_wrapping_and_clickable_padding() {
    let source = "<body style='margin:0;line-height:20px'>a <a href=x
        style='margin-left:calc(1px - 3px);padding:0 calc(50% - 20px) 0 calc(20px - 50%)'>b</a>";
    let scene = render(source, 60.);
    assert_eq!(scene.runs[1].x, 18.);
    assert_eq!(scene.hit_test(37., 1.), Some(0));
    assert_eq!(scene.hit_test(38., 1.), None);
    let narrow = render(source, 30.);
    assert_eq!((narrow.runs[1].x, narrow.runs[1].y), (3., 20.));
}

#[test]
fn calculated_line_height_uses_font_size_across_resize_and_restyle() {
    let source = "<link rel=stylesheet href=theme><body style='margin:0'>
        <div style='line-height:calc(125% - 1px)'><a href=x>one two</a></div>";
    let doc = parse([source.as_bytes()], None).unwrap();
    for (sheet, height) in [("div{font-size:20px}", 24.), ("div{font-size:12px}", 14.)] {
        let styles = crate::css::compute(&doc, &|_| Some(sheet));
        // Fixed advances wrap only at the narrower width, independent of font size.
        for (width, lines) in [(320., 2.), (1024., 1.)] {
            let scene = layout(&doc, &styles, width, &|text, _| text.len() as f64 * 50.);
            let last = scene.runs.last().unwrap();
            assert_eq!(last.height, height);
            assert_eq!(last.y, (lines - 1.) * height);
            assert_eq!(scene.height, lines * height);
            assert_eq!(scene.hit_test(last.x, last.y + height - 1.), Some(0));
            assert_eq!(scene.hit_test(last.x, last.y + height), None);
        }
    }
}

#[test]
fn container_line_height_tracks_restyle_and_survives_viewport_reflow() {
    let source = "<link rel=stylesheet href=theme><body style='margin:0'>
        <main style='container-type:inline-size;padding:10px'>
        <div style='line-height:calc(20px + sign(10cqw - 30px)*5px)'>
        <a href=x>one two</a></div></main>";
    let doc = parse([source.as_bytes()], None).unwrap();
    for (width, height) in [(200, 15.), (300, 20.), (400, 25.)] {
        let sheet = format!("main {{width:{width}px}}");
        let styles = crate::css::compute(&doc, &|_| Some(&sheet));
        // Only the declared content width affects this calculation. A
        // viewport resize must not substitute the viewport or padding box.
        for viewport in [320., 1024.] {
            let scene = layout(&doc, &styles, viewport, &|text, _| text.len() as f64 * 30.);
            let last = scene.runs.last().unwrap();
            assert_eq!(last.height, height);
            assert_eq!(last.y, if width == 200 { 10. + height } else { 10. });
            assert_eq!(scene.hit_test(last.x, last.y + height - 1.), Some(0));
            assert_eq!(scene.hit_test(last.x, last.y + height), None);
        }
    }
}

#[test]
fn normal_line_height_reflows_like_a_factor_while_percentages_stay_fixed() {
    let source = "<link rel=stylesheet href=theme><body style='margin:0;font-size:40px'>
        <div style='font-size:20px'><a href=x>one two</a></div>";
    let doc = parse([source.as_bytes()], None).unwrap();
    for (value, height) in [("normal", 23.), ("calc(1.2)", 24.), ("120%", 48.)] {
        let sheet = format!("body{{line-height:{value}}}");
        let styles = crate::css::compute(&doc, &|_| Some(&sheet));
        // One map must serve both widths without recomputing inherited lengths.
        for (width, lines) in [(320., 2.), (1024., 1.)] {
            let scene = layout(&doc, &styles, width, &|text, _| text.len() as f64 * 50.);
            let last = scene.runs.last().unwrap();
            assert_eq!(last.height, height);
            assert_eq!(last.y, (lines - 1.) * height);
            assert_eq!(scene.height, lines * height);
            assert_eq!(scene.hit_test(last.x, scene.height - 1.), Some(0));
            assert_eq!(scene.hit_test(last.x, scene.height), None);
        }
    }
}
