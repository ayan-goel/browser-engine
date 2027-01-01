//! Boxes from shop and news pages: layers below the page, cut shadows and
//! rows of floats that set the width of what holds them.
use engine::{
    css,
    html::parse,
    image::Images,
    layout::{Paint, Rect, Scene},
    paint::{Painter, View},
    styled,
    svg::Drawing,
};

/// Every character is ten pixels wide.
fn page(html: &str, width: f64) -> (Scene, Images) {
    let html = format!("<!doctype html><style>body{{margin:0;line-height:20px}}</style>{html}");
    let doc = parse([html.as_bytes()], None).unwrap();
    let window = (width, 100.);
    let mut styles = css::compute_for_view(&doc, &|_| None, Default::default(), window);
    let mut images = Images::default();
    css::attach(&mut styles, &mut images, &mut |images, name| {
        images.insert_drawing(Drawing::file(&engine::image::inline(name)?)?)
    });
    let measure = |text: &str, _| text.chars().count() as f64 * 10.;
    let scene = styled::with_images(&doc, &styles, width, &measure, &|_| None);
    (scene, images)
}

fn fill(html: &str, color: u32) -> Rect {
    let (scene, _) = page(html, 200.);
    let mut found = scene.items.iter().filter(
        |item| matches!(item.paint, Paint::Fill { color: c } | Paint::Rounded { color: c, .. } if c == color),
    );
    found.next().expect("the box paints").bounds
}

fn pixels(html: &str, width: usize, height: usize) -> Vec<[u8; 3]> {
    let (scene, images) = page(html, width as f64);
    let view = View {
        width,
        height,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let rgba = Painter::new()
        .unwrap()
        .render(&scene, &images, view)
        .unwrap();
    rgba.chunks(4).map(|p| [p[0], p[1], p[2]]).collect()
}

const RED: u32 = 0xff0000ff;

#[test]
fn a_layer_below_zero_lies_under_everything_else_on_the_page() {
    // A bar across the top is not the page's background.
    for position in ["absolute", "fixed"] {
        let html = format!(
            "<div style='background:lime;height:20px'></div>\
             <b style='position:{position};inset:0 0 auto;height:40px;background:red;z-index:-1'></b><p>More</p>"
        );
        let shown = pixels(&html, 20, 60);
        let at = |y: usize| shown[y * 20 + 10];
        assert_eq!((at(10), at(30)), ([0, 255, 0], [255, 0, 0]), "{position}");
    }
}

#[test]
fn an_inset_path_cuts_a_box_and_its_shadow() {
    let at = |path: &str, x: usize, y: usize| {
        let html = format!(
            "<div style='height:20px;background:lime'></div><div style='margin:0 20px;height:20px;\
             background:blue;box-shadow:0 0 0 100vw red;clip-path:{path}'></div>"
        );
        pixels(&html, 60, 60)[y * 60 + x]
    };
    for path in ["inset(0 -100vw)", "inset(0% -40px 0 -40px round 3px)"] {
        let seen = [(5, 10), (5, 30), (30, 30), (5, 50)].map(|(x, y)| at(path, x, y));
        let white = [255; 3];
        assert_eq!(
            seen,
            [[0, 255, 0], [255, 0, 0], [0, 0, 255], white],
            "{path}"
        );
    }
    assert_eq!(at("inset(0 50% 0 0)", 50, 30), [255; 3]);
    // A script would open this one. Without it the box must not stay lost.
    assert_eq!(at("inset(0 60px 0 0)", 30, 30), [0, 0, 255]);
}

#[test]
fn a_box_sized_by_its_content_has_room_for_all_its_floats() {
    for wrap in ["float:left", "width:max-content", "display:inline-block"] {
        for (rule, width) in [("", 90.), ("clear:left", 30.)] {
            let html = format!(
                "<style>p{{float:left;margin:0;width:30px;{rule}}}</style>\
                 <div style='{wrap};background:red'><p>a</p> <p>b</p> <p>c</p></div>"
            );
            let html = html.replace("background:red", "background:red;height:20px");
            assert_eq!(fill(&html, RED).width, width, "{wrap} {rule}");
        }
    }
    // Text stands beside them.
    let html =
        "<div style='float:left;background:red'><p style='float:left;margin:0'>ab</p>cde</div>";
    assert_eq!(fill(html, RED).width, 50.);
}

#[test]
fn a_raised_menu_in_the_header_does_not_bury_a_caption_under_its_photo() {
    // The menu ranks with its header above everything. It lies at the bottom
    // of the page all the same, and what it holds reaches over the card.
    let menu = "<div style='position:relative'><div style='position:relative;z-index:9;height:10px'>\
        <div style='position:absolute;z-index:-1;top:0;width:100%;opacity:0'>\
        <p style='position:relative;margin:0;height:60px'>Menu</p></div></div></div>";
    let card = "<div style='position:relative;height:40px'>\
        <div style='position:relative;height:40px;background:red'></div>\
        <b style='position:absolute;inset:0;z-index:2;background:lime'></b></div>";
    for html in [card.to_owned(), format!("{menu}{card}")] {
        assert_eq!(pixels(&html, 20, 60)[30 * 20 + 10], [0, 255, 0]);
    }
    // Without such a conflict the higher box still covers the lower one.
    let cover = "<div style='position:relative;height:40px'><b style='position:absolute;\
        inset:0;z-index:2;background:lime'></b></div><div style='position:relative;z-index:3;\
        height:40px;margin-top:-40px;background:red'></div>";
    assert_eq!(pixels(cover, 20, 60)[30 * 20 + 10], [255, 0, 0]);
}
