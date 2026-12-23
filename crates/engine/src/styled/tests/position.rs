use super::*;

#[test]
fn position_removes_sibling_space_and_preserves_source_owners() {
    for mode in ["absolute", "fixed"] {
        let scene = render(
            &format!(
                "<body style='margin:0;line-height:20px'><div style='height:10px'></div>\
            <main style='padding-left:5px;width:40px'><a href=over id=dup style='position:{mode};padding:2px'>AA BB</a>\
            <a href=under id=dup style='display:block;height:50px;background:red'>X</a></main>"
            ),
            100.,
        );
        assert_eq!(scene.height, 60.);
        assert_eq!(scene.links, ["over", "under"]);
        assert_eq!(scene.anchors["dup"], 12.);
        assert_eq!(
            scene.link_bounds(0),
            Some(Rect {
                x: 5.,
                y: 10.,
                width: 54.,
                height: 24.
            })
        );
        assert_eq!(scene.hit_test(5., 10.), Some(0));
        assert_eq!(scene.hit_test(58., 33.), Some(0));
        assert_eq!(scene.hit_test(59., 33.), None);
        assert_eq!(scene.hit_test(5., 34.), Some(1));
        assert_eq!(scene.runs[0].text, "X");
        assert_eq!(scene.runs[0].y, 10.);
    }
}

#[test]
fn position_auto_width_wraps_at_viewport_and_respects_unbreakable_minimum() {
    let html = "<body style='margin:0;line-height:20px'><a href=x style='position:absolute;margin:0 auto;padding:2px'>AAA BB</a>";
    for (width, expected, height) in [(100., 64., 24.), (52., 52., 44.), (19., 34., 44.)] {
        let scene = render(html, width);
        assert_eq!(
            scene.link_bounds(0),
            Some(Rect {
                x: 0.,
                y: 0.,
                width: expected,
                height
            })
        );
        assert_eq!(scene.height, height);
    }
}

#[test]
fn position_nested_offsets_and_fixed_descendants_do_not_enlarge_document() {
    let page = "<body style='margin:0;line-height:20px'><div style='height:8px'></div>\
        <div style='position:fixed;width:60px;padding:4px'><div style='height:6px'></div>\
        <a href=inner style='position:absolute;width:50%;height:90px'></a></div>\
        <a href=under style='display:block;height:20px;background:red'></a>";
    let scene = render(page, 200.);
    assert_eq!(scene.height, 28.);
    assert_eq!(scene.links, ["inner", "under"]);
    assert_eq!(
        scene.link_bounds(0),
        Some(Rect {
            x: 4.,
            y: 18.,
            width: 34.,
            height: 90.
        })
    );
    assert_eq!(scene.hit_test(37., 18.), Some(0));
    // The parent still covers the link until its lower padding edge.
    assert_eq!(scene.hit_test(38., 18.), None);
    assert_eq!(scene.hit_test(38., 22.), Some(1));
    assert_eq!(scene.hit_test(68., 18.), Some(1));
}

#[test]
fn position_scroll_projects_the_same_fixed_clips_for_hits_and_replay() {
    use crate::image::Images;
    use crate::paint::{PaintError, Painter, View};
    let html = "<body style='margin:0'><div style='height:10px'></div>\
        <a href=f style='position:fixed;width:20px;height:10px;background:blue'></a>\
        <a href=a style='position:absolute;width:10px;height:10px;background:red'></a>\
        <a href=b style='display:block;height:80px;background:green'></a>";
    let mut scene = render(html, 64.);
    let fixed = scene
        .items
        .iter_mut()
        .find(|item| item.link == Some(0))
        .unwrap();
    fixed.clip = Some(Rect {
        x: 1.,
        y: 11.,
        width: 19.,
        height: 9.,
    });
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for scroll in [0., 10., 24.5, 0.] {
        let view = View {
            width: 128,
            height: 64,
            scale: 2.,
            scroll,
            focus: None,
        };
        let pixels = painter.render(&scene, &images, view).unwrap();
        for (x, y, hit, color) in [
            (
                3,
                12,
                Some(if scroll == 0. { 1 } else { 0 }),
                if scroll == 0. {
                    [255, 0, 0, 255]
                } else {
                    [0, 0, 255, 255]
                },
            ),
            (14, 11, Some(0), [0, 0, 255, 255]),
            (14, 10, Some(2), [0, 128, 0, 255]),
            (14, 20, Some(2), [0, 128, 0, 255]),
        ] {
            let at = 4 * (2 * y * view.width + 2 * x);
            assert_eq!(&pixels[at..at + 4], &color);
            assert_eq!(scene.hit_test_scrolled(x as f64, y as f64, scroll), hit);
        }
        let mut visits = 0;
        assert_eq!(
            painter.render_with_cancel(&scene, &images, view, || {
                visits += 1;
                visits == 3
            }),
            Err(PaintError::Cancelled)
        );
        assert!(painter.render(&scene, &images, view).unwrap() == pixels);
    }
}

#[test]
fn position_mutations_and_resize_match_fresh_scenes_and_pixels() {
    use crate::{
        css,
        image::Images,
        paint::{Painter, View},
    };
    let page = |style: &str| {
        format!(
            "<style>body{{margin:0;line-height:20px}}#x{{width:50%;height:30px;background:blue}}</style>\
        <a href=top id=x style='{style}'>AB</a><div style='height:80px;background:red'></div>"
        )
    };
    let mut doc = parse([page("").as_bytes()], None).unwrap();
    let id = *css::compute(&doc, &|_| None)
        .keys()
        .find(|&&id| {
            let NodeKind::Element { attributes, .. } = &doc.get(id).unwrap().kind else {
                return false;
            };
            attributes.contains_key("id")
        })
        .unwrap();
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for style in [
        "position:absolute",
        "position:fixed",
        "position:static",
        "position:fixed",
        "",
    ] {
        doc.set_attribute(id, "style", style).unwrap();
        let styles = css::compute(&doc, &|_| None);
        for width in [100, 60] {
            let scene = layout(&doc, &styles, width as f64, &|text, _| {
                text.len() as f64 * 10.
            });
            let fresh = render(&page(style), width as f64);
            assert_eq!(scene, fresh);
            let view = View {
                width,
                height: 60,
                scroll: 14.5,
                scale: 1.,
                focus: Some(0),
            };
            let actual = painter.render(&scene, &images, view).unwrap();
            let expected = Painter::new()
                .unwrap()
                .render(&fresh, &images, view)
                .unwrap();
            assert!(actual == expected);
            let fixed = style == "position:fixed";
            assert_eq!(
                scene.hit_test_scrolled(10., 22., view.scroll),
                fixed.then_some(0)
            );
        }
    }
}
