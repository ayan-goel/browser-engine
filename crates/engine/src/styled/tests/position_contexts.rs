use super::*;

#[test]
fn position_static_point_follows_wrapping_without_adding_a_line() {
    let page = "<body style='margin:0;line-height:20px'>AA BB<a href=x style='position:fixed'>X</a>\
        <a href=y style='display:block;position:absolute'>Y</a>C";
    for (width, x, y) in [(100., 50., 0.), (35., 20., 20.)] {
        let scene = render(page, width);
        assert_eq!(
            scene
                .runs
                .iter()
                .filter(|r| r.link.is_none())
                .map(|r| r.width)
                .sum::<f64>(),
            if width == 100. { 60. } else { 50. }
        );
        assert_eq!(
            scene.link_bounds(0),
            Some(Rect {
                x,
                y,
                width: 10.,
                height: 20.
            })
        );
        assert_eq!(
            scene.link_bounds(1),
            Some(Rect {
                x: 0.,
                y: y + 20.,
                width: 10.,
                height: 20.
            })
        );
        assert_eq!(scene.height, y + 40.);
    }
}

#[test]
fn position_inner_modes_keep_their_own_layout_and_ignore_out_of_flow_children() {
    for (display, width, height) in [
        ("inline-grid", 30., 40.),
        ("inline-flex", 50., 20.),
        ("inline-table", 50., 20.),
    ] {
        let page = format!(
            "<style>body{{margin:0;line-height:20px}} b{{display:table-cell}}</style>\
            <a href=a style='position:absolute;display:{display}'><b>AA</b><b>BBB</b></a>\
            <div style='height:2px'></div>"
        );
        let scene = render(&page, 120.);
        assert_eq!(
            scene.link_bounds(0),
            Some(Rect {
                x: 0.,
                y: 0.,
                width,
                height
            }),
            "{display}"
        );
        assert_eq!(scene.height, height);
    }
    for mode in ["flex", "grid"] {
        let page = format!(
            "<body style='margin:0;line-height:20px'><div style='display:{mode};padding:5px;height:40px'>\
            <a href=x style='width:40px;background:red'></a>\
            <a href=y style='position:fixed;width:50%;height:80px'></a></div>"
        );
        let scene = render(&page, 120.);
        assert_eq!(scene.height, 50.);
        assert_eq!(
            scene.link_bounds(0),
            Some(Rect {
                x: 5.,
                y: 5.,
                width: 40.,
                height: 40.
            })
        );
        assert_eq!(
            scene.link_bounds(1),
            Some(Rect {
                x: 5.,
                y: 5.,
                width: 60.,
                height: 80.
            })
        );
    }
}

#[test]
fn position_excludes_nested_children_from_minima_and_resolves_edges_on_resize() {
    let page = "<body style='margin:0;line-height:20px'><a href=x style='position:absolute;padding:0 10%'>\
        Hi<span style='position:fixed;width:300px;height:40px'></span></a>";
    for width in [100., 200.] {
        let scene = render(page, width);
        assert_eq!(scene.height, 20.);
        assert_eq!(scene.link_bounds(0).unwrap().width, 20. + width * 0.2);
        assert_eq!(scene.hit_test_scrolled(80., 25., 10.), Some(0));
    }
}

#[test]
fn position_preserves_margins_and_carries_translated_owners_through_atomic_scenes() {
    let html = "<body style='margin:0;line-height:20px'><div style='height:6px;margin-bottom:8px'></div>\
        <a href=x style='display:contents;position:fixed'><i style='position:absolute;display:block;width:30px;height:2px'></i></a>\
        <div style='margin-top:5px'>XX<span style='display:inline-block;padding:2px'>\
        <a href=y style='position:fixed;width:8px;height:6px'></a>AA</span></div>";
    let scene = render(html, 100.);
    assert_eq!(scene.links, ["x", "y"]);
    assert_eq!(scene.link_bounds(0).unwrap().y, 14.);
    assert_eq!(scene.link_bounds(1).unwrap().x, 22.);
    assert_eq!(scene.link_bounds(1).unwrap().y, 16.);
    assert_eq!(scene.height, 38.);
}

#[test]
fn position_transparent_principal_box_blocks_hits_across_its_gaps() {
    let scene = render(
        "<body style='margin:0'><i style='position:fixed;width:20px;height:8px'></i>\
        <a href=x style='display:block;background:red;height:40px'></a>",
        100.,
    );
    assert_eq!(scene.hit_test_scrolled(19., 7., 10.), None);
    assert_eq!(scene.hit_test_scrolled(20., 7., 10.), Some(0));
}

#[test]
fn position_escaped_inheritance_keeps_the_childs_own_static_role() {
    let scene = render(
        r"<body style='margin:0;line-height:20px'><div style='position:fixed'>AB<a href=x style='position:\69 nherit'>X</a></div>",
        100.,
    );
    assert_eq!(scene.height, 0.);
    assert_eq!(scene.hit_test_scrolled(20., 0., 17.), Some(0));
}

#[test]
fn position_image_reflow_uses_one_lookup_per_layout_and_keeps_the_source_link() {
    let html = b"<body style='margin:0'><a href=x><img style='position:fixed' alt=test></a>\
        <div style='height:50px'></div>";
    let doc = parse([html.as_slice()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for width in [16, 30, 16] {
        let calls = std::cell::Cell::new(0);
        let scene = with_images(&doc, &styles, 90., &|s, _| s.len() as f64 * 10., &|_| {
            calls.set(calls.get() + 1);
            Some(Picture {
                index: 0,
                width,
                height: 10,
            })
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(scene.height, 50.);
        assert_eq!(scene.link_bounds(0).unwrap().width, f64::from(width));
        assert_eq!(
            scene.hit_test_scrolled(f64::from(width) - 1., 9., 11.),
            Some(0)
        );
        assert_eq!(scene.hit_test_scrolled(f64::from(width), 9., 11.), None);
    }
}

#[test]
fn positioned_float_descendants_keep_local_exclusions_and_hits() {
    for scheme in ["absolute", "fixed"] {
        let html = format!(
            "<body style='margin:0;line-height:20px'>\
            <div style='position:{scheme};float:left;width:50px'>\
            <a href=inside style='float:right;width:20px;height:45px;background:red'></a>AB CD</div>\
            <a href=outside style='display:block;height:80px;background:blue'>XY</a>"
        );
        let scene = render(&html, 100.);
        assert_eq!(scene.links, ["inside", "outside"]);
        assert_eq!(scene.height, 80.);
        for (text, y) in [("AB", 0.), ("CD", 20.), ("XY", 0.)] {
            let run = scene.runs.iter().find(|r| r.text == text).unwrap();
            assert_eq!((run.x, run.y), (0., y));
        }
        // The float extends the auto-height positioned box by five pixels.
        // Its transparent left side still occludes the ordinary link.
        assert_eq!(scene.hit_test(29., 44.), None);
        assert_eq!(scene.hit_test(30., 44.), Some(0));
        assert_eq!(scene.hit_test(50., 44.), Some(1));
        assert_eq!(scene.hit_test(30., 45.), Some(1));
        assert_eq!(
            scene.hit_test_scrolled(30., 10., 35.),
            Some(if scheme == "fixed" { 0 } else { 1 })
        );
    }
}
