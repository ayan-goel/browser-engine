use super::*;

const STYLE: &str = "<style>body{margin:0;line-height:20px}g{display:table}r{display:table-row}c{display:table-cell}i{display:inline-block;font-style:normal}ruby{display:ruby}rb{display:ruby-base}rt{display:ruby-text;font-size:10px}</style>";

#[test]
fn inside_grid_uses_whole_box_minimum_and_preferred_widths() {
    let page = format!("{STYLE}<g><r><c><i>AAA BB</i></c><c>C</c></r><r><c>D</c><c>E</c></r></g>");
    for (width, second, y) in [(20., 30., 40.), (54., 44., 40.), (70., 60., 20.)] {
        let scene = render(&page, width);
        let find = |name: &str| scene.runs.iter().find(|r| r.text == name).unwrap();
        assert_eq!(find("C").x, second);
        assert_eq!((find("E").x, find("E").y), (second, y));
        assert_eq!(scene.height, y + 20.);
    }
}

#[test]
fn grid_and_inline_probe_share_one_image_lookup_even_at_depth() {
    let page = format!(
        "{STYLE}{}<a href=target><img id=pic alt=alt></a>{}",
        "<i><g><r><c>".repeat(40),
        "</c></r></g></i>".repeat(40)
    );
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    for width in [38, 45] {
        let lookups = std::cell::Cell::new(0);
        let scene = with_images(&doc, &styles, 320., &|s, _| s.len() as f64 * 10., &|_| {
            lookups.set(lookups.get() + 1);
            Some(Picture {
                index: 0,
                width,
                height: 20,
            })
        });
        assert_eq!(lookups.get(), 1);
        assert_eq!(scene.links, ["target"]);
        let y = scene.anchors["pic"] + 1.;
        assert_eq!(scene.hit_test(f64::from(width - 1), y), Some(0));
        assert_eq!(scene.hit_test(f64::from(width), y), None);
    }
}

#[test]
fn annotation_and_atomic_ascent_share_clearance() {
    let scene = render(
        &format!("{STYLE}<ruby><rb>A</rb><rt>xy</rt></ruby><i>X<br>Y</i>Z"),
        320.,
    );
    let y = |name: &str| scene.runs.iter().find(|r| r.text == name).unwrap().y;
    assert_eq!(y("X"), 0.);
    // The 16 px base is centered in the 20 px line. Its 10 px note
    // occupies the space above that em box without adding another line.
    assert_eq!(y("xy"), 12.);
    assert_eq!(y("A"), y("xy") + 10.);
    assert_eq!(y("A"), y("Y") + 2.);
    assert_eq!(y("Y"), y("Z"));
    assert_eq!(scene.height, 40.);
}

#[test]
fn grid_items_preserve_the_table_wrapper_and_caption_link_order() {
    let page = format!(
        "{STYLE}<style>z{{display:grid}}g{{display:inline-table}}k{{display:table-caption}}</style>\
         <z><span style='display:contents'><g><r><c><a id=cell href=detail>C</a></c></r>\
         <k><a id=cap href=caption>D</a></k></g></span><a href=next>E</a></z>"
    );
    for width in [60., 320.] {
        let scene = render(&page, width);
        // A visually reordered caption must not take the cell's focus index.
        assert_eq!(scene.links, ["detail", "caption", "next"]);
        assert_eq!(scene.anchors["cap"], 0.);
        assert_eq!(scene.anchors["cell"], 20.);
        for (y, index) in [(1., 1), (21., 0), (41., 2)] {
            assert_eq!(scene.hit_test(1., y), Some(index));
        }
        assert_eq!(scene.height, 60.);
    }
}
