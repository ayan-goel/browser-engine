use engine::{
    css, html,
    image::Images,
    paint::{Painter, View},
    styled,
};

#[test]
fn mixed_rgb_and_currentcolor_match_hex_at_every_pixel() {
    let view = View {
        width: 6,
        height: 4,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let draw = |color: &str, border: &str| {
        let page = format!(
            "<body style='margin:0;color:{color}'>\
             <div style='height:2px;background:currentcolor;border:1px solid {border}'></div>"
        );
        let doc = html::parse([page.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| panic!("unexpected stylesheet"));
        let scene = styled::layout(&doc, &styles, 6., &|_, _| panic!("unexpected text"));
        let pixels = Painter::new()
            .unwrap()
            .render(&scene, &Images::default(), view)
            .unwrap();
        (scene, pixels)
    };
    let (scene, pixels) = draw("rgb(100% 0 0 / 50%)", "rgba(0 0% 255)");
    assert_eq!(scene.height, 4.);
    assert_eq!(scene.items.len(), 5);
    let (reference, frame) = draw("#ff000080", "#00f");
    assert_eq!(scene, reference);
    assert_eq!(pixels, frame);
    // Alpha 128 over opaque white leaves 127 in green and blue.
    assert_eq!(pixels.len(), 6 * 4 * 4);
    for (i, pixel) in pixels.chunks_exact(4).enumerate() {
        let edge = matches!(i % 6, 0 | 5) || matches!(i / 6, 0 | 3);
        let expected = if edge {
            [0, 0, 255, 255]
        } else {
            [255, 127, 127, 255]
        };
        assert_eq!(pixel, expected, "pixel {i}");
    }
}
