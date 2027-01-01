//! Boxes the way current sites write them: sized by content, cut with an
//! ellipsis, centered with a transform and painted in layers.
use engine::{
    css,
    html::{NodeKind, parse},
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

fn texts(html: &str) -> Vec<(String, f64, f64)> {
    let (scene, _) = page(html, 200.);
    let runs = scene.runs.iter().filter(|run| !run.text.is_empty());
    runs.map(|r| (r.text.clone(), r.x, r.y)).collect()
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
const DOT: &str =
    "data:image/svg+xml,%3Csvg viewBox='0 0 1 1'%3E%3Crect width='1' height='1'/%3E%3C/svg%3E";

#[test]
fn widths_follow_the_content_when_asked() {
    for (width, expected) in [
        ("fit-content", 70.),
        ("max-content", 70.),
        ("min-content", 40.),
        ("auto", 200.),
        ("fit-content;max-width:50px", 50.),
        ("fit-content;width:30px", 30.),
        ("30px;width:-moz-fit-content", 70.),
    ] {
        let html = format!("<div style='background:red;width:{width}'>ab four</div>");
        assert_eq!(fill(&html, RED).width, expected, "{width}");
    }
    let long = "<div style='background:red;width:fit-content'>more words than one line has</div>";
    assert_eq!(fill(long, RED).width, 200.);
    let centered = "<div style='background:red;width:fit-content;margin:auto'>four</div>";
    assert_eq!(fill(centered, RED).x, 80.);
}

#[test]
fn a_cut_line_ends_in_an_ellipsis_only_when_it_is_too_long() {
    let cut = "white-space:nowrap;overflow:hidden;text-overflow:ellipsis;width:100px";
    let one = |text: &str| texts(&format!("<div style='{cut}'>{text}</div>"));
    assert_eq!(one("0123456789"), [("0123456789".into(), 0., 0.)]);
    assert_eq!(one("01234567890"), [("012345678\u{2026}".into(), 0., 0.)]);
    // Text of another style after the mark is gone as well.
    assert_eq!(
        one("0123456789<b>bold</b>"),
        [("012345678\u{2026}".into(), 0., 0.)]
    );
    let shown =
        texts("<div style='white-space:nowrap;text-overflow:ellipsis;width:50px'>0123456</div>");
    assert_eq!(shown[0].0, "0123456");
}

#[test]
fn a_clamped_block_keeps_only_its_first_lines() {
    let html = "<div style='overflow:hidden;-webkit-line-clamp:2;width:50px;background:red'>\
        one two three four</div><p style='margin:0'>after";
    let texts = texts(html);
    let lines: Vec<_> = texts.iter().map(|t| (t.0.as_str(), t.2)).collect();
    assert_eq!(lines, [("one", 0.), ("two\u{2026}", 20.), ("after", 40.)]);
    assert_eq!(fill(html, RED).height, 40.);
}

#[test]
fn placed_boxes_move_by_their_own_size_and_keep_what_they_hold() {
    let html = "<div style='position:relative;height:100px'><div style='position:absolute;top:50%;\
        left:50%;transform:translate(-50%,-50%) rotate(3deg);width:40px;height:20px;background:red'>\
        <i style='position:absolute;right:0'>x</i></div></div>";
    let bounds = fill(html, RED);
    assert_eq!((bounds.x, bounds.y), (80., 40.));
    assert_eq!(texts(html), [("x".into(), 110., 40.)]);
}

#[test]
fn a_layer_below_zero_lies_over_the_backgrounds_around_it() {
    let html = "<div style='background:#0f0;position:relative;z-index:0'>text\
        <b style='position:absolute;inset:0;background:red;z-index:-1'></b></div>";
    let (scene, _) = page(html, 200.);
    let order: Vec<_> = scene
        .items
        .iter()
        .map(|item| match item.paint {
            Paint::Fill { color } => color,
            _ => 0,
        })
        .collect();
    assert_eq!(order, [0x00ff00ff, RED, 0]);
}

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
fn any_box_that_hides_its_overflow_cuts_what_it_holds() {
    for display in ["block", "flex", "grid", "inline-block"] {
        let html = format!(
            "<div style='display:{display};overflow:hidden;width:30px;height:10px'>\
             <p style='margin:0;width:90px;height:40px;background:red'></p></div>"
        );
        let (scene, _) = page(&html, 200.);
        let item = scene
            .items
            .iter()
            .find(|i| i.paint == Paint::Fill { color: RED });
        let shown = item.unwrap().visible();
        assert_eq!((shown.width, shown.height), (30., 10.), "{display}");
    }
}

#[test]
fn backgrounds_repeat_fit_and_stack() {
    let black = |html: &str| -> String {
        let pixels = pixels(html, 8, 2);
        let dark = pixels[..8]
            .iter()
            .map(|p| if *p == [0; 3] { '#' } else { '.' });
        dark.collect()
    };
    for (layers, expected) in [
        ("0 0/2px 2px", "########"),
        ("0 0/2px 2px no-repeat", "##......"),
        ("right/2px 2px no-repeat", "......##"),
        ("center/contain no-repeat", "...##..."),
        ("0 0/cover no-repeat", "########"),
        ("3px 0/1px 1px no-repeat", "...#...."),
        ("0 0/1px 1px space", "########"),
    ] {
        let html = format!("<div style=\"height:2px;background:url({DOT}) {layers}\"></div>");
        // The address has quotes of its own, so it is escaped for the attribute.
        let html = html.replace(DOT, &DOT.replace('\'', "%27"));
        assert_eq!(black(&html), expected, "{layers}");
    }
    let stacked = "<div style='height:2px;background:linear-gradient(90deg,#000 50%,transparent 50%),\
        linear-gradient(45deg,#fff,#fff) #000'></div>";
    assert_eq!(black(stacked), "####....");
    let round = "<div style='width:8px;height:8px;border-radius:50%;\
        background:radial-gradient(#000,#000 99%,#000)'></div>";
    assert_ne!(black(round), "########");
}

#[test]
fn a_mask_paints_the_color_only_where_the_picture_has_ink() {
    let address = DOT.replace('\'', "%27");
    let html = format!(
        "<div style='height:2px;background:#00f;-webkit-mask:url({address}) 0 0/2px 2px no-repeat'></div>"
    );
    let row = &pixels(&html, 8, 2)[..8];
    assert_eq!(row[..2], [[0, 0, 255]; 2]);
    assert_eq!(row[2..], [[255; 3]; 6]);
    // A picture that never arrives leaves no solid block behind.
    let missing = "<div style='height:2px;background:#00f;mask-image:url(gone.svg)'></div>";
    assert_eq!(pixels(missing, 8, 2), [[255; 3]; 16]);
}

#[test]
fn text_through_its_background_takes_a_color_from_it() {
    let html = "<h1 style='background:linear-gradient(90deg,#f00,#00f);-webkit-background-clip:text;\
        color:transparent'>Title</h1>";
    let (scene, _) = page(html, 200.);
    let [item] = scene.items[..] else {
        panic!("only the text paints: {:?}", scene.items)
    };
    assert!(matches!(
        item.paint,
        Paint::Text {
            color: Some(0x7f007fff),
            ..
        }
    ));
}

#[test]
fn variables_reach_every_text_property() {
    let html = "<div style='--f:Courier New,monospace;--s:30px;--w:700;--h:2;font-family:var(--f);\
        font-size:var(--s);font-weight:var(--w);line-height:var(--h)'>x</div>";
    let (scene, _) = page(html, 200.);
    let run = &scene.runs[0];
    assert!(run.font.is_monospace() && run.font.bold);
    assert_eq!((run.font.size, run.height), (30., 60.));
}

#[test]
fn page_rules_reach_the_parts_of_a_drawing() {
    let html = "<style>.i{fill:currentColor;color:#f00}.i .b{fill:var(--c);stroke:none}</style>\
        <p style='--c:#0f0'><svg class=i><path class=a /><path class=b /></svg></p>";
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let ink = |wanted: &str| {
        let mut found = styles.iter().filter(|(id, _)| {
            let kind = &doc.get(**id).unwrap().kind;
            matches!(kind, NodeKind::Element { attributes, .. } | NodeKind::Foreign { attributes, .. }
                if attributes.get("class").is_some_and(|c| c == wanted))
        });
        found
            .next()
            .and_then(|(_, style)| style.ink())
            .map(str::to_owned)
    };
    assert_eq!(ink("i").as_deref(), Some("fill:#ff0000ff;"));
    assert_eq!(ink("a"), None);
    assert_eq!(ink("b").as_deref(), Some("fill:#00ff00ff;stroke:none;"));
}

#[test]
fn html_inside_a_drawing_has_no_style_and_breaks_nothing() {
    let html =
        "<svg><foreignObject><div class=x><p>in</p></div></foreignObject></svg><p class=x>out";
    assert_eq!(texts(html).len(), 1);
}

#[test]
fn comparisons_work_on_every_edge() {
    let html = |edges: &str| format!("<div style='background:red;height:10px;{edges}'></div>");
    for (edges, width) in [
        ("margin:0 max(1rem,10%)", 160.),
        ("margin:0 clamp(5px,1rem,8px)", 184.),
        ("margin:0 min(30px,50%)", 140.),
        ("margin-inline:max(3px,(100% - 100px)/2)", 100.),
    ] {
        assert_eq!(fill(&html(edges), RED).width, width, "{edges}");
    }
}
