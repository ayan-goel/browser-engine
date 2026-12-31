use super::*;

fn positions(scene: &Scene) -> Vec<(&str, f64, f64)> {
    scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect()
}

#[test]
fn opposite_sides_expire_independently_and_links_follow_lines() {
    let scene = render(
        "<body style='margin:0;line-height:10px'>\
        <a href=first style='float:left;width:30px;height:20px'></a>\
        <a href=last style='float:right;width:20px;height:10px'></a>\
        <a href=text>aa bb cc dd ee ff gg hh</a>",
        100.,
    );
    assert_eq!(
        positions(&scene),
        [
            ("aa bb", 30., 0.),
            ("cc dd", 30., 10.),
            ("ee ff gg", 0., 20.),
            ("hh", 0., 30.)
        ]
    );
    assert_eq!(scene.links, ["first", "last", "text"]);
    assert_eq!(scene.hit_test(29., 19.), Some(0));
    assert_eq!(scene.hit_test(30., 19.), Some(2));
    assert_eq!(scene.hit_test(80., 9.), Some(1));
    assert_eq!(scene.hit_test(80., 10.), None);
    assert_eq!(scene.hit_test(0., 20.), Some(2));
}

#[test]
fn same_side_packing_drop_and_unbreakable_group() {
    let scene = render(
        "<style>body{margin:0;line-height:10px}a{float:left;width:30px;height:30px}</style>\
        <a href=a></a><a href=b style='height:10px'></a>\
        <a href=c id=c style='width:50px;height:10px'></a>12345",
        90.,
    );
    assert_eq!(scene.hit_test(30., 9.), Some(1));
    assert_eq!(scene.anchors["c"], 10.);
    assert_eq!(scene.hit_test(30., 10.), Some(2));
    assert_eq!(positions(&scene), [("12345", 30., 20.)]);
}

#[test]
fn ordinary_blocks_share_exclusions_but_roots_contain_them() {
    for (mode, y) in [("block", 0.), ("flow-root", 37.)] {
        let html = format!(
            "<body style='margin:0;line-height:10px'>\
            <div style='display:{mode}'><span style='float:left;width:20px;height:30px;margin:3px 2px 4px'></span></div>\
            <div id=b>X</div>"
        );
        let scene = render(&html, 90.);
        assert_eq!(scene.anchors["b"], y);
        assert_eq!(
            positions(&scene),
            [("X", if y == 0. { 24. } else { 0. }, y)]
        );
    }
}

#[test]
fn shrink_to_fit_includes_edges_with_auto_margins_zero() {
    for (width, x, y) in [(100., 37., 0.), (42., 0., 22.), (26., -7., 22.)] {
        let html = "<body style='margin:0;line-height:10px'>\
            <a id=a href=first style='float:right;padding:0 4px;border:1px solid red;margin:0 auto 0 3px'>ab cd</a>X";
        let scene = render(html, width);
        let rect = scene.link_bounds(0).unwrap();
        assert_eq!(rect.x, x + 3.);
        assert_eq!(rect.width, width.clamp(33., 63.) - 3.);
        assert_eq!(scene.anchors["a"], 0.);
        assert_eq!(scene.runs.last().unwrap().y, y);
    }
}

#[test]
fn following_block_background_stays_under_the_float() {
    let scene = render(
        "<body style='margin:0;line-height:20px'><a href=a style='float:left;width:30px;height:20px;background:red'></a><div style='background:blue'>X</div>",
        100.,
    );
    assert_eq!(scene.hit_test(0., 0.), Some(0));
    assert_eq!(scene.hit_test(30., 0.), None);
}

#[test]
fn a_line_crossing_a_dropped_float_avoids_both_boxes() {
    let scene = render(
        "<body style='margin:0;line-height:20px'><b style='float:left;width:50px;height:10px'></b><b style='float:right;width:60px;height:40px'></b>X",
        100.,
    );
    assert_eq!(positions(&scene), [("X", 0., 10.)]);
}

#[test]
fn image_arrival_remeasures_once_per_width_and_preserves_anchors() {
    let html = "<body style='margin:0;line-height:10px'><a href=x><img id=pic alt=alt style='float:right;width:50%'></a>AA BB CC DD";
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let measure = |text: &str, _| text.len() as f64 * 10.;
    for width in [100., 160.] {
        let missing = layout(&doc, &styles, width, &measure);
        assert_eq!(missing.runs[0].text, "alt");
        let calls = std::cell::Cell::new(0);
        let scene = with_images(&doc, &styles, width, &measure, &|_| {
            calls.set(calls.get() + 1);
            Some(Picture {
                width: 20,
                height: 10,
                index: 0,
            })
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(scene.anchors["pic"], 0.);
        let rect = scene.link_bounds(0).unwrap();
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (width / 2., 0., width / 2., width / 4.)
        );
        assert_eq!(scene.hit_test(width - 1., width / 4. - 1.), Some(0));
        assert_eq!(scene.hit_test(width, width / 4. - 1.), None);
        assert_eq!(
            scene.runs[0].text,
            if width == 100. { "AA BB" } else { "AA BB CC" }
        );
    }
}

mod replay;

#[test]
fn list_marker_is_outside_and_grid_and_flex_items_stay_in_flow() {
    let scene = render(
        "<body style='margin:0;line-height:10px'><a href=item style='display:list-item;float:right;width:30px'>A</a>B",
        100.,
    );
    assert_eq!(scene.runs[0].text, "•");
    assert!(scene.runs[0].x + scene.runs[0].width < 70.);
    assert_eq!(scene.runs[1].x, 70.);
    for role in ["grid", "flex"] {
        let html = format!(
            "<body style='margin:0;line-height:10px'><div style='display:{role}'>\
            <span style='display:contents'><b style='float:right;width:20px'>X</b></span></div>Y"
        );
        assert_eq!(
            positions(&render(&html, 100.)),
            [("X", 0., 0.), ("Y", 0., 10.)]
        );
    }
}

#[test]
fn discarded_or_boxless_float_cannot_reserve_a_band() {
    let html = "<body style='margin:0;line-height:10px'><i hidden style='float:left;width:40px;height:20px'>Q</i>\
    <span style='display:contents;float:left;width:40px;height:20px'>X</span>Y";
    assert_eq!(positions(&render(html, 100.)), [("XY", 0., 0.)]);
}

#[test]
fn preformatted_tabs_and_overflow_use_the_content_origin() {
    let html = "<body style='margin:0;line-height:10px;white-space:pre'><span style='float:left;width:20px;height:20px'></span>\tX\n0123456789";
    let scene = render(html, 100.);
    assert_eq!(
        positions(&scene),
        [(" ", 20., 0.), ("X", 80., 0.), ("0123456789", 0., 20.)]
    );
}

#[test]
fn full_bands_jump_without_stepping_and_zero_height_cannot_block() {
    let html = "<body style='margin:0;line-height:0'><i style='float:right;width:100%;height:0'></i>\
        <a href=x style='float:left;width:100%;height:1000000px'></a><b>Y</b>";
    let scene = render(html, 100.);
    assert_eq!(scene.hit_test(99., 0.), Some(0));
    assert_eq!(positions(&scene), [("Y", 0., 1000000.)]);
}

#[test]
fn fixed_height_contains_exclusions_but_leaves_float_ink_scrollable() {
    let html = "<body style='margin:0;line-height:10px'><div style='display:flow-root;height:10px'>\
        <a href=x style='float:right;width:30px;height:60px'></a></div>Y";
    let scene = render(html, 100.);
    assert_eq!(scene.height, 60.);
    assert_eq!(positions(&scene), [("Y", 0., 10.)]);
    assert_eq!(scene.hit_test(99., 59.), Some(0));
}

/// Backgrounds from the bottom up, by their red channel and left edge.
fn fills(scene: &Scene) -> Vec<(u8, f64)> {
    let fill = |item: &Item| match item.paint {
        Paint::Fill { color } => Some(((color >> 24) as u8, item.bounds.x)),
        _ => None,
    };
    scene.items.iter().filter_map(fill).collect()
}

#[test]
fn a_float_moves_and_paints_with_its_relative_ancestor() {
    // An earlier outer float stays put beneath the later relative box.
    let html = "<style>body{margin:0;line-height:10px}.f{float:right;width:20px;height:10px}\
        </style><i class=f style='background:#010000'></i>\
        <main style='position:relative;left:5px;background:#020000'>\
        <div style='background:#030000'><b class=f style='background:#040000'></b>X</div>\
        </main>";
    let scene = render(html, 100.);
    assert_eq!(fills(&scene), [(1, 80.), (2, 5.), (3, 5.), (4, 65.)]);
}

#[test]
fn an_independent_relative_box_leaves_outer_floats_waiting() {
    let html = "<style>body{margin:0;line-height:10px}.f{float:right;width:20px;height:30px}\
        </style><div><i class=f style='background:#010000'></i>\
        <main style='position:relative;left:5px;display:flow-root;background:#020000'>X</main>\
        <div style='background:#030000'>Y</div></div>";
    let scene = render(html, 100.);
    // The outer float still waits for the block after the relative box.
    let fills = fills(&scene);
    let at = |red| fills.iter().position(|fill| fill.0 == red).unwrap();
    assert!(at(1) > at(3), "{fills:?}");
    assert_eq!(fills[at(1)].1, 80.);
}
