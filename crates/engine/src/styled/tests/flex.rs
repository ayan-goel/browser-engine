use super::*;

fn positions(scene: &Scene) -> Vec<(&str, f64, f64)> {
    scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect()
}

#[test]
fn anonymous_groups_ignore_whitespace_only_runs_and_wrap_together() {
    let html = "<body style='margin:0;line-height:20px'><div style='display:flex'>\
        AA<!--split--><span hidden>skip</span> <span style='display:contents'>BB</span>\
        <a href=first style='width:20px'>C</a> \n <span style='white-space:pre;display:contents'>  </span>\
        <a href=last>D</a></div>E";
    let scene = render(html, 60.);
    // The first group and C start at 50 and 20. D freezes at 10,
    // leaving 50 px to share in that same 5:2 proportion.
    assert_eq!(scene.runs[0].text, "AA");
    assert_eq!(scene.runs[1].text, "BB");
    assert_eq!(scene.runs[1].y, 20.);
    assert!((scene.runs[2].x - 250. / 7.).abs() < 1e-8);
    assert!((scene.runs[3].x - 50.).abs() < 1e-8);
    assert_eq!(scene.runs[4].y, 40.);
    assert_eq!(scene.links, ["first", "last"]);
    assert_eq!(scene.hit_test(49., 39.), Some(0));
    assert_eq!(scene.hit_test(51., 39.), Some(1));
    assert_eq!(scene.hit_test(61., 39.), None);
    assert_eq!(
        positions(&render(html, 320.)),
        [
            ("AA BB", 0., 0.),
            ("C", 50., 0.),
            ("D", 70., 0.),
            ("E", 0., 20.)
        ]
    );
}

#[test]
fn shrink_freezes_at_content_and_overflows_without_wrapping_the_row() {
    let page = "<body style='margin:0;line-height:20px'><div style='display:block flex'>\
        <a href=a style='width:80px'>AAAAAA</a><a href=b style='width:40px'>B</a>\
        <a href=c style='width:20px'>C</a></div>";
    for (width, b, c, end) in [
        (320., 80., 120., 140.),
        (105., 60., 90., 105.),
        (90., 60., 80., 90.),
        (70., 60., 70., 80.),
    ] {
        let scene = render(page, width);
        assert_eq!(
            positions(&scene),
            [("AAAAAA", 0., 0.), ("B", b, 0.), ("C", c, 0.)]
        );
        assert_eq!(scene.hit_test(end - 1., 19.), Some(2));
        assert_eq!(scene.hit_test(end, 19.), None);
    }
}

#[test]
fn definite_cross_size_and_noncollapsing_edges_preserve_links() {
    let scene = render(
        "<body style='margin:0;line-height:20px'>\
        <div style='display:flex;width:100px;height:52px;padding:3px'>\
        <span style='display:contents'><a id=x href=a style='width:20%;margin:2px;padding:3px;border:1px solid red'>\
        <div style='margin-top:5px'>X</div></a></span>\
        <a href=b style='height:24px;margin-left:auto'>Y</a></div>Z",
        320.,
    );
    assert_eq!(
        positions(&scene),
        [("X", 9., 14.), ("Y", 93., 3.), ("Z", 0., 58.)]
    );
    assert_eq!(scene.anchors["x"], 5.);
    for (x, y, hit) in [
        (4., 5., None),
        (5., 5., Some(0)),
        (32., 52., Some(0)),
        (32., 53., None),
        (33., 5., None),
        (93., 26., Some(1)),
        (93., 27., None),
    ] {
        assert_eq!(scene.hit_test(x, y), hit, "{x} {y}");
    }
}

#[test]
fn nested_auto_widths_do_not_repeat_descendant_measurement() {
    for depth in [253, 254, 255] {
        let page = format!(
            "<style>i{{display:flex;padding-left:1px}}</style>{}X",
            "<i>".repeat(depth)
        );
        let result = parse([page.as_bytes()], None);
        if depth == 255 {
            assert_eq!(
                result.unwrap_err(),
                crate::html::ParseError::Limit("nesting")
            );
            continue;
        }
        let doc = result.unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let calls = std::cell::Cell::new(0);
        let scene = layout(&doc, &styles, 320., &|_, _| {
            calls.set(calls.get() + 1);
            10.
        });
        assert_eq!(calls.get(), 2);
        assert_eq!(scene.runs[0].x, 8. + depth as f64);
    }
}

#[test]
fn overlapping_siblings_keep_source_paint_order_and_first_id_owner() {
    let scene = render(
        "<body style='margin:0;line-height:20px'><div style='display:flex'>\
        <a href=a id=x style='width:40px'>AAAA</a>\
        <a href=b id=x style='width:30px;margin-left:-10px;margin-top:1px;background:red'>B</a>\
        <a href=c style='width:10px'></a></div>",
        320.,
    );
    assert_eq!(scene.links, ["a", "b", "c"]);
    assert_eq!(scene.anchors["x"], 0.);
    assert_eq!(scene.hit_test(29., 1.), Some(0));
    assert_eq!(scene.hit_test(30., 1.), Some(1));
    assert_eq!(scene.hit_test(60., 19.), Some(2));
}

#[test]
fn scaled_picture_keeps_its_intrinsic_floor_then_stretches_to_the_row() {
    let page = "<body style='margin:0;line-height:20px'><div style='display:flex'>\
        <img style='width:80%'><span style='width:80px;height:35px'>X</span></div>";
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let scene = with_images(&doc, &styles, 100., &|_, _| 10., &|_| {
        Some(Picture {
            index: 0,
            width: 60,
            height: 30,
        })
    });
    assert_eq!(scene.runs[0].x, 60.);
    assert_eq!(
        scene.items[0].bounds,
        Rect {
            x: 0.,
            y: 0.,
            width: 60.,
            height: 35.
        }
    );
}

#[test]
fn wide_row_shrinks_once_per_item_and_reserves_the_last_link() {
    // Each 20 px basis reaches its 10 px content floor.
    // A shared probe must measure each word only once before placement.
    let page = format!(
        "<body style='margin:0;line-height:20px'><div style='display:flex'>\
        {}<a href=last style='width:20px'>Z</a></div>",
        "<span style='width:20px'>A</span>".repeat(1023)
    );
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let calls = std::cell::Cell::new(0);
    let scene = layout(&doc, &styles, 10240., &|_, _| {
        calls.set(calls.get() + 1);
        10.
    });
    assert_eq!(calls.get(), 2048);
    assert_eq!(scene.runs.last().unwrap().x, 10230.);
    assert_eq!(scene.hit_test(10229., 1.), None);
    assert_eq!(scene.hit_test(10230., 1.), Some(0));
    assert_eq!(scene.height, 20.);
}

mod replay;
