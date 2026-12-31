use engine::{
    css, html,
    image::Images,
    paint::{Painter, View},
    styled,
};

fn draw(css: &str, width: usize, height: usize) -> Vec<u8> {
    let page = format!(
        "<style>body{{margin:0}}a{{display:block;width:100%;height:{height}px;{css}}}</style><a href=link></a>"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::layout(&doc, &styles, width as f64, &|_, _| panic!("no text"));
    Painter::new()
        .unwrap()
        .render(
            &scene,
            &Images::default(),
            View {
                width,
                height,
                scale: 1.,
                scroll: 0.,
                focus: None,
            },
        )
        .unwrap()
}

#[test]
fn cardinal_gradient_uses_pixel_centers() {
    assert_eq!(
        draw("background:linear-gradient(to right,red,blue)", 2, 1),
        [191, 0, 64, 255, 64, 0, 191, 255]
    );
    assert_eq!(
        draw(
            "background:blue;background-image:linear-gradient(transparent,red)",
            1,
            2
        ),
        [64, 0, 191, 255, 191, 0, 64, 255]
    );
}

#[test]
fn directional_and_cascade_matrix() {
    // At two pixels the centers are 25% and 75%. Preserve both samples
    // per row to distinguish an unsupported declaration from a solid fill.
    let down = [0xbf0040ffu32, 0x4000bfff];
    let up = [down[1], down[0]];
    let green = [0x008000ff; 2];
    let white = [0xffffffff; 2];
    let inherited = "background-image:linear-gradient(red,blue)";
    let cases = [
        ("linear-gradient(red,blue)", false, down),
        ("linear-gradient(to bottom,red,blue)", false, down),
        ("linear-gradient(to top,red,blue)", false, up),
        ("linear-gradient(to left,red,blue)", true, up),
        ("linear-gradient(TO RIGHT,red,blue)", true, down),
        ("linear-gradient(0,red,blue)", false, up),
        ("linear-gradient(90deg,red,blue)", true, down),
        ("linear-gradient(180deg,red,blue)", false, down),
        ("linear-gradient(270deg,red,blue)", true, up),
        ("linear-gradient(-90deg,red,blue)", true, up),
        ("linear-gradient(450deg,red,blue)", true, down),
        ("linear-gradient(red 0%,blue 100%)", false, down),
        ("linear-gradient(#f00,#00f) white", false, down),
        (
            "green linear-gradient(rgb(255,0,0),hsl(240 100% 50%))",
            false,
            down,
        ),
        (
            "linear-gradient(red,blue);background-color:green",
            false,
            down,
        ),
        ("linear-gradient(red,blue);background:green", false, green),
        (
            "green; background-image:linear-gradient(red,blue);background-image:none",
            false,
            green,
        ),
        (
            "linear-gradient(red,blue);background-image:initial",
            false,
            white,
        ),
        ("linear-gradient(currentcolor,blue);color:red", false, down),
        (
            "var(--layer);--layer:linear-gradient(red,blue)",
            false,
            down,
        ),
        (
            "linear-gradient(var(--a),var(--b,blue));--a:red",
            false,
            down,
        ),
        ("green; background-image:var(--missing)", false, green),
        ("var(--missing)", false, white),
        (
            "green; background-image:linear-gradient(var(--x),red);--x:3px",
            false,
            green,
        ),
        ("linear-gradient(45px,red,blue)", false, green),
        ("linear-gradient(to diagonal,red,blue)", false, green),
        ("linear-gradient(red,,black)", false, green),
        ("linear-gradient(black)", false, green),
        ("linear-gradient(red 12% 3% 4deg,blue)", false, green),
        ("linear-gradient(red,80% blue 80%)", false, green),
        ("linear-gradient(red,blue),nothing", false, green),
        ("url(ignored) url(twice)", false, green),
    ];
    let mut failed = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (value, horizontal, expected) in cases {
        assert!(seen.insert(value));
        let (w, h) = if horizontal { (2, 1) } else { (1, 2) };
        let actual = draw(&format!("background:green;background:{value}"), w, h);
        if actual != expected.map(u32::to_be_bytes).as_flattened() {
            failed.push((value, actual));
        }
    }
    assert_eq!(seen.len(), 32);
    println!(
        "Local gradients selected=32 passed={} failed={} skipped=0",
        32 - failed.len(),
        failed.len()
    );
    assert!(failed.is_empty(), "{failed:?}");
    assert_eq!(
        draw(inherited, 1, 2),
        down.map(u32::to_be_bytes).as_flattened()
    );
}

#[test]
fn clipped_and_cancelled_replay_keeps_original_coordinates() {
    let source=b"<style>body{margin:0}a{display:block;height:8px;background:linear-gradient(red,blue)}</style><a href=next></a>";
    let doc = html::parse([source.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::layout(&doc, &styles, 8., &|_, _| 0.);
    let view = View {
        width: 16,
        height: 16,
        scale: 2.,
        scroll: 0.,
        focus: None,
    };
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let mut probes = 0;
    let cancelled = painter.render_with_cancel(&scene, &images, view, || {
        probes += 1;
        probes == 6
    });
    assert_eq!(cancelled, Err(engine::paint::PaintError::Cancelled));
    let full = painter.render(&scene, &images, view).unwrap();
    let half = View { height: 8, ..view };
    let band = painter.render_window(&scene, &images, half, 5).unwrap();
    assert_eq!(band, &full[5 * 64..13 * 64]);
    assert_eq!(
        painter
            .render(
                &scene,
                &images,
                View {
                    scroll: 2.5,
                    ..half
                }
            )
            .unwrap(),
        band
    );
    assert_eq!(scene.hit_test_scrolled(7.5, 5., 2.5), Some(0));
    assert_eq!(scene.hit_test_scrolled(7.5, 5.5, 2.5), None);
}

#[path = "gradients/controls.rs"]
mod controls;
