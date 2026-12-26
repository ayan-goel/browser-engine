use super::*;

fn before_and_after(source: &str, width: f64) -> (Scene, Scene) {
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let measure = |s: &str, _: Font| s.len() as f64 * 10.;
    let pending = layout(&doc, &styles, width, &measure);
    let picture = Picture {
        index: 0,
        width: 100,
        height: 50,
    };
    let loaded = with_images(&doc, &styles, width, &measure, &|_| Some(picture));
    (pending, loaded)
}

#[test]
fn reserved_inline_box_and_following_text_stay_put_after_decode() {
    let source = "<body style='margin:0;line-height:20px'>12345678901234567890\
        <a href='x'><img id='pic' alt='hello' width='50' height='40' style='width:50%'></a>next";
    for width in [320., 1024.] {
        let (pending, loaded) = before_and_after(source, width);
        let (x, y) = if width == 320. { (0., 20.) } else { (200., 0.) };
        let bounds = Rect {
            x,
            y,
            width: width / 2.,
            height: 40.,
        };
        assert!(
            pending
                .items
                .iter()
                .all(|item| !matches!(item.paint, Paint::Image { .. }))
        );
        assert_eq!(pending.runs[1].text, "hello");
        assert_eq!((pending.runs[1].x, pending.runs[1].y), (x, y));
        assert_eq!(pending.runs.last(), loaded.runs.last());
        for scene in [&pending, &loaded] {
            assert_eq!(scene.link_bounds(0), Some(bounds));
            assert_eq!(scene.anchors["pic"], y);
            assert_eq!(scene.hit_test(x + width / 2. - 1., y + 39.), Some(0));
            assert_eq!(scene.runs.last().unwrap().x, x + width / 2.);
            assert_eq!(scene.height, y + 40. + BELOW);
        }
    }
}

#[test]
fn one_declared_side_uses_alt_metrics_until_intrinsic_ratio_is_known() {
    let (pending, loaded) = before_and_after(
        "<body style='margin:0;line-height:20px'><img width='50' alt='one two'>x<br>after",
        320.,
    );
    assert_eq!(pending.runs[0].text, "one");
    assert_eq!(pending.runs[1].text, "two");
    assert_eq!(pending.runs[2].x, 50.);
    assert_eq!(pending.runs.last().unwrap().y, 40. + BELOW);
    assert_eq!(loaded.runs[0].x, 50.);
    assert_eq!(loaded.runs.last().unwrap().y, 25. + BELOW);
    let (pending, loaded) = before_and_after(
        "<body style='margin:0;line-height:20px'><img height='30' alt='abc'>x",
        320.,
    );
    assert_eq!(pending.runs.last().unwrap().x, 30.);
    assert_eq!(loaded.runs.last().unwrap().x, 60.);
    assert_eq!(pending.height, 30. + BELOW);
    assert_eq!(loaded.height, 30. + BELOW);
}

#[test]
fn a_pending_image_without_alt_reserves_both_axes() {
    let (pending, loaded) =
        before_and_after("<body style='margin:0'><img width='70' height='35'>x", 320.);
    assert_eq!(pending.runs, loaded.runs);
    assert_eq!(pending.runs[0].x, 70.);
    // The initial line is one pixel shorter than the picture's descender.
    assert_eq!((pending.height, loaded.height), (38.6015625, 38.6015625));
}
