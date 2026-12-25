use engine::{
    css, html,
    image::Images,
    layout::Scene,
    paint::{Painter, View},
    styled,
};

fn layout(rule: &str) -> Scene {
    let page = format!(
        "<style>body{{margin:0}}a{{display:block;box-sizing:border-box;width:10px;height:10px;background:red;{rule}}}</style><a href=read></a>"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 20., &|_, _| 0.)
}

fn pixels(scene: &Scene, scale: usize) -> Vec<u8> {
    let view = View {
        width: 10 * scale,
        height: 10 * scale,
        scale: scale as f64,
        scroll: 0.,
        focus: None,
    };
    Painter::new()
        .unwrap()
        .render(scene, &Images::default(), view)
        .unwrap()
}

#[test]
fn circle_inner_edge_and_hit_share_the_same_center() {
    let scene = layout("border:2px solid blue;border-radius:50%");
    for scale in [1, 2] {
        let data = pixels(&scene, scale);
        for (i, rgba) in data.as_chunks::<4>().0.iter().enumerate() {
            let x = (i % (10 * scale)) as f64;
            let y = (i / (10 * scale)) as f64;
            let x = (x + 0.5) / scale as f64;
            let y = (y + 0.5) / scale as f64;
            let d = (x - 5.).powi(2) + (y - 5.).powi(2);
            let expected = if d > 25. {
                [255; 4]
            } else if d > 9. {
                [0, 0, 255, 255]
            } else {
                [255, 0, 0, 255]
            };
            assert_eq!(*rgba, expected, "{x} {y}");
            assert_eq!(scene.hit_test(x, y), (d <= 25.).then_some(0));
        }
    }
}

#[test]
fn independent_side_shorthands_and_color_order() {
    let scene = layout(
        "border:2px solid black;border-color:red blue white green;border-top:thin solid yellow;border-right-color:purple",
    );
    let data = pixels(&scene, 1);
    for (x, y, color) in [
        (5, 0, 0xffff00ff_u32),
        (9, 4, 0x800080ff),
        (6, 9, 0xffffffff),
        (0, 2, 0x008000ff),
        (5, 1, 0xff0000ff),
    ] {
        let i = 4 * (y * 10 + x);
        assert_eq!(data[i..i + 4], color.to_be_bytes());
    }
}

#[test]
fn local_corner_matrix() {
    // At y=0.5 the gap on each side of a 10 px box is
    // r - sqrt(r² - (r - 0.5)²). Count excluded pixel centers.
    let cases = [
        ("border-radius:0", 0),
        ("border-radius:1px", 0),
        ("border-radius:2px", 1),
        ("border-radius:3px", 1),
        ("border-radius:4px", 2),
        ("border-radius:5px", 3),
        ("border-radius:500px", 3),
        ("border-radius:50%", 3),
        ("border-radius:100%", 3),
        ("border-radius:40%", 2),
        ("border-radius:30%", 1),
        ("border-radius:.25em", 2),
        ("border-radius:.125rem", 1),
        ("border-radius:50% / 20%", 2),
        ("border-radius:2px / 5px", 1),
        ("border-radius:100% / 40%", 2),
        ("--r:5px;border-radius:var(--r)", 3),
        ("border-radius:var(--r,4px)", 2),
        ("border-radius:2px!important;border-radius:5px", 1),
        ("border-radius:4px;border-radius:-1px", 2),
        ("border-radius:3px;border-radius:5px /", 1),
        ("border-radius:3px;border-radius:var(--missing)", 0),
        ("border-radius:2px;border-radius:unset", 0),
        ("border-radius:4px;border-radius:initial", 0),
    ];
    let mut seen = std::collections::HashSet::new();
    let mut failed = Vec::new();
    let mut painter = Painter::new().unwrap();
    let view = View {
        width: 10,
        height: 10,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let images = Images::default();
    for (source, gap) in cases {
        assert!(seen.insert(source));
        let scene = layout(source);
        let frame = painter.render(&scene, &images, view).unwrap();
        for i in 0..10 {
            let inside = (gap..10 - gap).contains(&i);
            let ink = if inside { [255, 0, 0, 255] } else { [255; 4] };
            if frame[i * 4..i * 4 + 4] != ink
                || scene.hit_test(i as f64 + 0.5, 0.5) != inside.then_some(0)
            {
                failed.push((source, i));
                break;
            }
        }
    }
    assert_eq!(seen.len(), 24);
    println!(
        "Local radii selected=24 passed={} failed={} skipped=0",
        24 - failed.len(),
        failed.len()
    );
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn round_gradient_keeps_sampling_rectangle_and_color_inheritance() {
    let scene = layout("background:linear-gradient(black,white);border-radius:50%");
    let data = pixels(&scene, 1);
    assert_eq!(data[..4], [255; 4]);
    assert_eq!(data[20..24], [13, 13, 13, 255]);
    let doc=html::parse([b"<main style='border-color:blue green red black'><div style='border:2px solid white;border-color:inherit;border-right-color:yellow'></div></main>".as_slice()],None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let current = styles.values().find(|s| s.border_width.left == 2.).unwrap();
    assert_eq!(
        current.border_colors(),
        [0x0000ffff, 0xffff00ff, 0xff0000ff, 0x000000ff].into()
    );
}

#[test]
fn ordinary_display_items_retain_their_storage() {
    use engine::layout::{Item, Paint};
    let bytes = std::mem::size_of::<Item>();
    println!("item {bytes}, paint {}", std::mem::size_of::<Paint>());
    #[cfg(target_pointer_width = "64")]
    assert!(bytes <= 112);
}
