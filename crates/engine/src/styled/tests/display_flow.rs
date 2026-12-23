use super::*;
use crate::{
    image::Images,
    paint::{Painter, View},
};

fn scene_for(value: &str, width: usize) -> Scene {
    // A dropped declaration hides the link, even for the default inline mode.
    let source = format!(
        "<body style='margin:0;line-height:20px'>A\
         <a id=target href=next style='display:none;display:{value};\
         width:50%;padding:0 5px;background:red'>X</a>B"
    );
    render(&source, width as f64)
}

fn pixels(scene: &Scene, width: usize) -> Vec<u8> {
    let view = View {
        width,
        height: 60,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    Painter::new()
        .unwrap()
        .render(scene, &Images::default(), view)
        .unwrap()
}

#[test]
fn aliases_match_block_and_inline_scenes_and_frames() {
    for width in [320, 1024] {
        for (canonical, aliases) in [
            ("block", &["flow", "flow block", "block flow"][..]),
            ("inline", &["inline flow", "flow inline"][..]),
        ] {
            let scene = scene_for(canonical, width);
            let frame = pixels(&scene, width);
            // The fixed ten-pixel advance gives an inline box of 20 px including
            // padding. Only the block honors the width and breaks both lines.
            let (x, y, span, height) = if canonical == "block" {
                (0, 20, width / 2 + 10, 60.)
            } else {
                (10, 0, 20, 20.)
            };
            assert_eq!(scene.height, height);
            assert_eq!(scene.anchors["target"], y as f64);
            assert_eq!(
                scene.link_bounds(0),
                Some(Rect {
                    x: x as f64,
                    y: y as f64,
                    width: span as f64,
                    height: 20.,
                })
            );
            assert_eq!(scene.hit_test((x + span - 1) as f64, y as f64), Some(0));
            assert_eq!(scene.hit_test((x + span) as f64, y as f64), None);
            let offset = 4 * (y * width + x);
            assert_eq!(&frame[offset..offset + 4], [255, 0, 0, 255]);

            for alias in aliases {
                let actual = scene_for(alias, width);
                assert_eq!(actual, scene, "{alias} at {width}");
                assert!(pixels(&actual, width) == frame, "{alias} at {width}");
            }
        }
    }
}

#[test]
fn inline_list_spellings_share_the_same_decorated_fragment_and_frame() {
    for width in [320, 1024] {
        let expected = scene_for("inline list-item", width);
        let frame = pixels(&expected, width);
        // The marker adds two advances between the padding and the X.
        assert_eq!(expected.height, 20.);
        assert_eq!(expected.link_bounds(0).unwrap().width, 40.);
        assert_eq!(expected.runs[1].text, "• ");
        assert_eq!((expected.runs[1].x, expected.runs[2].x), (15., 35.));
        for alias in [
            "list-item inline",
            "flow inline list-item",
            "inline flow list-item",
            "flow list-item inline",
            "inline list-item flow",
            "list-item inline flow",
            "list-item flow inline",
        ] {
            let actual = scene_for(alias, width);
            assert_eq!(actual, expected, "{alias} at {width}");
            assert!(pixels(&actual, width) == frame, "{alias} at {width}");
        }
    }
}
