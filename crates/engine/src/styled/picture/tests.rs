use super::*;

fn render(source: &str, width: f64, loaded: bool) -> Scene {
    let doc = crate::html::parse([source.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let picture = Picture {
        index: 0,
        width: 20,
        height: 10,
    };
    with_images(&doc, &styles, width, &|s, _| s.len() as f64 * 10., &|_| {
        loaded.then_some(picture)
    })
}

#[test]
fn block_image_uses_parent_size_before_centering_and_collapsing_margins() {
    let source = "<body style='margin:0;line-height:40px'>\
        <div style='height:5px;margin-bottom:6px'></div>\
        <a href='next'><img id='pic' width='15' style='display:block;width:50%;\
        margin:10px auto 7px;padding:3px;border:2px solid red;background-color:white'></a>\
        <div style='margin-top:4px'>after</div>";
    for width in [320., 1024.] {
        let scene = render(source, width, true);
        let rect = Rect {
            x: width / 4.,
            y: 20.,
            width: width / 2.,
            height: width / 4.,
        };
        assert_eq!(scene.anchors["pic"], 15.);
        assert_eq!(scene.items[0].bounds.width, rect.width + 10.);
        assert_eq!(scene.items[0].paint, Paint::Fill { color: 0xffffffff });
        assert_eq!(scene.items[5].paint, Paint::Image { index: 0 });
        assert_eq!(scene.items[5].bounds, rect);
        assert_eq!(scene.hit_test(rect.x - 5., 15.), Some(0));
        assert_eq!(scene.hit_test(rect.x - 6., 15.), None);
        assert_eq!(scene.runs[0].y, rect.height + 32.);
    }
}

#[test]
fn declared_block_space_survives_arrival_without_a_line_height_floor() {
    for loaded in [false, true] {
        let scene = render(
            "<body style='margin:0;line-height:40px'>\
             <img alt='alt' width='50' height='10' style='display:block;padding:5px'>after",
            320.,
            loaded,
        );
        assert_eq!(scene.runs.last().unwrap().y, 20.);
        if loaded {
            assert_eq!(scene.items[0].bounds.height, 10.);
            assert_eq!(scene.items[0].bounds.width, 50.);
        } else {
            assert_eq!(scene.runs[0].text, "alt");
            assert_eq!((scene.runs[0].x, scene.runs[0].y), (5., 5.));
        }
    }
}
