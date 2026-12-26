use super::*;

const ROLES: &str = "<style>k{display:table-column}j{display:table-column-group}t{display:table-caption}s{display:inline-table;text-decoration:none}</style>";

#[test]
fn tracks_constrain_shared_widths_and_paint_below_row_and_cell() {
    let page = format!(
        "{STYLE}{ROLES}<g><j style='width:80px;background:red'>\
        <k style='width:30px;background:blue'></k><k></k></j><j style='width:20px'></j>\
        <r><c>A</c><c>B</c><c>C</c></r><r style='background:green'>\
        <c style='background:black'>D</c><c>E</c></r></g>"
    );
    // The first column keeps its own width, and the second takes the group's.
    let near = render(&page, 64.);
    let second = 10. + 20. * 0.34;
    assert!((near.runs[1].x - second).abs() < 1e-9);
    assert!((near.runs[2].x - second - 10. - 70. * 0.34).abs() < 1e-9);
    let scene = render(&page, 320.);
    assert_eq!(
        positions(&scene),
        [
            ("A", 0., 0.),
            ("B", 30., 0.),
            ("C", 110., 0.),
            ("D", 0., 20.),
            ("E", 30., 20.)
        ]
    );
    let mut painter = Painter::new().unwrap();
    let frame = painter
        .render(
            &scene,
            &Images::default(),
            View {
                width: 140,
                height: 45,
                scroll: 0.,
                scale: 1.,
                focus: None,
            },
        )
        .unwrap();
    let pixel = |x, y| &frame[(y * 140 + x) * 4..][..4];
    assert_eq!(pixel(29usize, 19usize), [0, 0, 255, 255]);
    assert_eq!(pixel(30, 19), [255, 0, 0, 255]);
    assert_eq!(pixel(110, 19), [255; 4]);
    assert_eq!(pixel(29, 39), [0, 0, 0, 255]);
    assert_eq!(pixel(30, 39), [0, 128, 0, 255]);
}

#[test]
fn repaired_caption_sets_minimum_and_stays_outside_grid_border() {
    let body = "<k style='width:20px'></k><c><a href=b id=dup>B</a></c>\
         <t style='padding:2px;background:red'><a href=a id=dup>ABC D</a></t><t>T</t>";
    let scene = render(&format!("{STYLE}{ROLES}{body}after"), 100.);
    assert_eq!(
        scene,
        render(&format!("{STYLE}{ROLES}<g>{body}</g>after"), 100.)
    );
    assert_eq!(
        positions(&scene),
        [
            ("ABC", 2., 2.),
            ("D", 2., 22.),
            ("T", 0., 44.),
            ("B", 0., 64.),
            ("after", 0., 84.)
        ]
    );
    assert_eq!(scene.links, ["b", "a"]);
    assert_eq!(scene.anchors["dup"], 64.);
    assert_eq!(scene.hit_test(3., 3.), Some(1));
    assert_eq!(scene.hit_test(1., 65.), Some(0));
    assert_eq!(scene.items[0].bounds.width, 34.);
    let scene = render(
        &format!("{STYLE}{ROLES}<g style='border:2px solid blue;width:50%'>{body}</g>"),
        120.,
    );
    assert_eq!(
        positions(&scene),
        [("ABC D", 2., 2.), ("T", 0., 24.), ("B", 2., 46.)]
    );
    assert_eq!(scene.items[0].bounds.width, 64.);
    assert_eq!(scene.height, 68.);
}

#[test]
fn first_row_aligns_and_whole_inline_wrapper_wraps_with_its_caption() {
    let page = format!(
        "{STYLE}{ROLES}A<s style='margin:2px auto 3px;padding:4px;border:1px solid red;width:40px'>\
        <t>X</t><r>BB CC</r><r>D</r></s>E"
    );
    assert_eq!(
        positions(&render(&page, 70.)),
        [
            ("A", 0., 27.),
            ("X", 10., 2.),
            ("BB", 15., 27.),
            ("CC", 15., 47.),
            ("D", 15., 67.),
            ("E", 60., 27.)
        ]
    );
    assert_eq!(
        positions(&render(&page, 59.)),
        [
            ("A", 0., 0.),
            ("X", 0., 22.),
            ("BB", 5., 47.),
            ("CC", 5., 67.),
            ("D", 5., 87.),
            ("E", 0., 115.)
        ]
    );
}

#[test]
fn orphan_tracks_in_an_inline_form_one_atomic_table() {
    let page = format!("{STYLE}{ROLES}A<span><k style='width:30px'></k> <c>B</c><c>C</c></span>D");
    let scene = render(&page, 60.);
    assert_eq!(
        positions(&scene),
        [
            ("A", 0., 0.),
            ("B", 10., 0.),
            ("C", 40., 0.),
            ("D", 50., 0.)
        ]
    );
    assert_eq!(
        scene,
        render(
            &format!("{STYLE}{ROLES}A<s><k style='width:30px'></k><c>B</c><c>C</c></s>D"),
            60.
        )
    );
}

#[test]
fn ignored_column_descendants_cannot_claim_ids_links_ordinals_or_image_lookups() {
    let page = format!(
        "{STYLE}{ROLES}<style>li{{display:list-item;list-style-type:decimal;list-style-position:outside}}</style>\
        <g><j><div><li>bad</li><a id=same href=skip>bad<img></a></div>\
        <k><li>bad</li><img><a href=lost id=real>bad</a></k></j><r><li id=same><a href=x id=real><img alt=A></a></li></r></g>"
    );
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let calls = std::cell::Cell::new(0);
    let scene = with_images(&doc, &styles, 320., &|s, _| s.len() as f64 * 10., &|_| {
        calls.set(calls.get() + 1);
        None
    });
    assert_eq!(calls.get(), 1);
    assert_eq!(scene.links, ["x"]);
    assert_eq!(scene.anchors["same"], 0.);
    assert_eq!(scene.anchors["real"], 0.);
    assert_eq!(
        scene
            .runs
            .iter()
            .map(|r| r.text.as_str())
            .collect::<Vec<_>>(),
        ["1.", "A"]
    );
}

mod replay;
