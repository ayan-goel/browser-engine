use super::*;

fn positions(scene: &Scene) -> Vec<(&str, f64, f64)> {
    scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect()
}

#[test]
fn implicit_rows_group_adjacent_text_and_separate_item_margins() {
    let scene = render(
        "<body style='margin:0;line-height:20px'>\
        <div style='display:grid;padding:2px'>A<!--gap--><b hidden>skip</b> B\
        <a href=x style='display:contents'> C<span id=s style='margin:3px 5px 7px'>D</span></a> \n\
        <a href=y style='display:run-in;margin:4px 0 6px'>E</a>F</div>",
        100.,
    );
    assert_eq!(scene.height, 104.);
    assert_eq!(scene.anchors["s"], 25.);
    assert_eq!(scene.links, ["x", "y"]);
    assert_eq!(scene.hit_test(92., 25.), Some(0));
    assert_eq!(scene.hit_test(93., 25.), None);
    assert_eq!(scene.hit_test(97., 55.), None);
    assert_eq!(scene.hit_test(97., 56.), Some(1));
    assert_eq!(positions(&scene).last(), Some(&("F", 2., 82.)));
    assert!(
        scene
            .runs
            .iter()
            .filter(|r| r.y == 2.)
            .map(|r| r.width)
            .sum::<f64>()
            == 50.
    );
}

#[test]
fn share_positive_space_over_fixed_auto_empty_and_anonymous_rows() {
    let html = "<body style='margin:0;line-height:20px'><main style='display:grid;height:100px;width:90px'>\
        <span style='height:10px;background:red'></span> \n A\
        <a href=x id=b style='border:2px solid blue'></a>  \n\
        <a href=y style='width:50%;margin:1px auto 5px'><span id=c>B</span></a></main>Z";
    // Base heights 10, 20, 4 and 26 leave ten spare pixels per track.
    let scene = render(html, 320.);
    assert_eq!(
        positions(&scene),
        [("A", 0., 20.), ("B", 22.5, 65.), ("Z", 0., 100.)]
    );
    assert_eq!((scene.anchors["b"], scene.anchors["c"]), (52., 65.));
    assert_eq!(scene.items[0].bounds.height, 10.);
    assert_eq!(scene.hit_test(89., 63.), Some(0));
    assert_eq!(scene.hit_test(89., 64.), None);
    assert_eq!(scene.hit_test(67., 94.), Some(1));
    assert_eq!(scene.hit_test(68., 94.), None);
    assert_eq!(scene.hit_test(67., 95.), None);
    let small = render(&html.replace("height:100px", "height:30px"), 320.);
    assert_eq!(
        positions(&small),
        [("A", 0., 10.), ("B", 22.5, 35.), ("Z", 0., 30.)]
    );
    assert_eq!(small.hit_test(67., 54.), Some(1));
}

#[test]
fn column_minimum_overflows_a_narrow_grid_and_reflows_at_used_width() {
    let html = "<body style='margin:0;line-height:20px'><main style='display:grid'>\
        <span style='padding:2px'>abc de</span><a href=x>F</a></main>";
    for (width, right, y) in [(25., 34., 44.), (54., 54., 44.), (80., 80., 24.)] {
        let scene = render(html, width);
        assert_eq!(scene.hit_test(right - 1., y), Some(0));
        assert_eq!(scene.hit_test(right, y), None);
        assert_eq!(scene.height, y + 20.);
    }
}

#[test]
fn inline_grid_fits_the_widest_row_and_aligns_to_the_first_line() {
    let html = "<body style='margin:0;line-height:20px'>X<a href=x style='display:inline-grid'>A BC<span>DEF</span></a>Y";
    assert_eq!(
        positions(&render(html, 90.)),
        [
            ("X", 0., 0.),
            ("A BC", 10., 0.),
            ("DEF", 10., 20.),
            ("Y", 50., 0.)
        ]
    );
    let narrow = render(html, 27.);
    assert_eq!(
        positions(&narrow),
        [
            ("X", 0., 0.),
            ("A", 0., 20.),
            ("BC", 0., 40.),
            ("DEF", 0., 60.),
            ("Y", 0., 80.)
        ]
    );
    assert_eq!(narrow.hit_test(29., 79.), Some(0));
    assert_eq!(narrow.hit_test(30., 79.), None);
}

#[test]
fn run_in_grid_resolves_at_receiver_and_keeps_source_targets() {
    let html = "<body style='margin:0;line-height:20px'><a href=x style='display:grid run-in;width:50%'>\
        A<span id=i>B</span></a><div style='padding-left:15px;width:80px'>C</div>";
    let scene = render(html, 320.);
    assert_eq!(
        positions(&scene),
        [("A", 15., 0.), ("B", 15., 20.), ("C", 55., 0.)]
    );
    assert_eq!(scene.anchors["i"], 20.);
    assert_eq!(scene.hit_test(54., 39.), Some(0));
    assert_eq!(scene.hit_test(55., 39.), None);
}

#[test]
fn image_arrival_changes_intrinsic_column_once_and_preserves_ratio() {
    let html = b"<body style='margin:0;line-height:20px'><main style='display:grid;height:80px'>\
        <a href=x style='display:contents'><img alt=abc id=pic></a><a href=y>Y</a></main>";
    let doc = parse([html.as_slice()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for loaded in [false, true] {
        let calls = std::cell::Cell::new(0);
        let scene = with_images(&doc, &styles, 20., &|s, _| s.len() as f64 * 10., &|_| {
            calls.set(calls.get() + 1);
            loaded.then_some(Picture {
                index: 4,
                width: 60,
                height: 30,
            })
        });
        assert_eq!(calls.get(), 1);
        let (right, y) = if loaded { (60., 45.) } else { (30., 40.) };
        assert_eq!(scene.anchors["pic"], 0.);
        assert_eq!(scene.hit_test(right - 1., 0.), Some(0));
        assert_eq!(scene.hit_test(right - 1., y), Some(1));
        if loaded {
            let item = scene
                .items
                .iter()
                .find(|i| i.paint == Paint::Image { index: 4 })
                .unwrap();
            assert_eq!((item.bounds.width, item.bounds.height), (60., 30.));
            assert_eq!(scene.hit_test(0., 30.), None);
        } else {
            assert_eq!(scene.runs[0].text, "abc");
        }
    }
}

#[test]
fn auto_margins_use_spare_space_after_fitting_the_item() {
    let html = "<body style='margin:0;line-height:20px'><main style='display:grid;height:80px'>\
        <a id=x href=x style='margin:auto;padding:2px'>AA BB</a></main>";
    for (width, x, y, right) in [(100., 23., 28., 77.), (34., 0., 18., 34.)] {
        let scene = render(html, width);
        assert_eq!(scene.anchors["x"], y + 2.);
        assert_eq!(scene.hit_test(x - 1., y), None);
        assert_eq!(scene.hit_test(x, y), Some(0));
        assert_eq!(scene.hit_test(right - 1., y), Some(0));
        assert_eq!(scene.hit_test(right, y), None);
    }
}

mod replay;

#[test]
fn a_percentage_picture_in_a_flex_box_never_widens_its_column() {
    // The text ends where the column does, so it reports the column's width.
    for (width, used) in [("90%", 270.), ("clamp(160px,90%,224px)", 224.)] {
        for direction in ["row", "column"] {
            let page = format!(
                "<body style='margin:0;line-height:20px'><main style='display:grid;\
                grid-template-columns:1fr;width:300px'><aside style='display:flex;\
                flex-direction:{direction}'><img style='width:{width}'></aside>\
                <p style='margin:0;text-align:right'>X</p></main>"
            );
            let doc = parse([page.as_bytes()], None).unwrap();
            let styles = crate::css::compute(&doc, &|_| None);
            let scene = with_images(&doc, &styles, 800., &|_, _| 10., &|_| {
                Some(Picture {
                    index: 0,
                    width: 900,
                    height: 900,
                })
            });
            assert_eq!(scene.items[0].bounds.width, used, "{width} {direction}");
            assert_eq!(scene.runs[0].x, 290., "{width} {direction}");
        }
    }
}
