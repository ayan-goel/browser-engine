use engine::{
    css, html,
    image::Images,
    paint::{Painter, View},
    styled,
};

#[test]
fn mixed_rgb_and_currentcolor_match_hex_at_every_pixel() {
    compare(
        "color:rgb(100% 0 0 / 50%)",
        "rgba(0 0% 255)",
        "color:#ff000080",
        "#00f",
        [255, 127, 127, 255],
        [0, 0, 255, 255],
    );
}

#[test]
fn calculated_foreground_and_border_match_every_hex_pixel() {
    compare(
        "color:rgba(calc(70 + sign(1em - 15px)*10) calc(20%*2) calc(306/2)/calc(.25 + .25))",
        "rgb(calc(17*3),calc(101 - sign(1em)),calc(255/2))",
        "color:#50669980",
        "#336480",
        [167, 178, 204, 255],
        [51, 100, 128, 255],
    );
}

#[test]
fn inherited_custom_channels_and_alpha_match_every_hex_pixel() {
    compare(
        "--primary:400 0 0;--alpha:50%;--edge:255;color:rgb(var(--primary) / var(--alpha))",
        "rgba(0 0 var(--edge))",
        "color:#ff000080",
        "#00f",
        [255, 127, 127, 255],
        [0, 0, 255, 255],
    );
}

fn compare(
    color: &str,
    border: &str,
    hex: &str,
    edge_hex: &str,
    inside: [u8; 4],
    outside: [u8; 4],
) {
    let view = View {
        width: 6,
        height: 4,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let draw = |color: &str, border: &str| {
        let page = format!(
            "<body style='margin:0;{color}'>\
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
    let (scene, pixels) = draw(color, border);
    assert_eq!(scene.height, 4.);
    assert_eq!(scene.items.len(), 5);
    let (reference, frame) = draw(hex, edge_hex);
    assert_eq!(scene, reference);
    assert_eq!(pixels, frame);
    assert_eq!(pixels.len(), 6 * 4 * 4);
    for (i, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
        let edge = matches!(i % 6, 0 | 5) || matches!(i / 6, 0 | 3);
        let expected = if edge { outside } else { inside };
        assert_eq!(*pixel, expected, "pixel {i}");
    }
}
