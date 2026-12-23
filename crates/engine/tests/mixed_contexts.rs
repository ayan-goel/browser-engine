use engine::{
    css,
    html::parse,
    layout::Scene,
    styled::{self, Picture},
};

const STYLES: &str = "<style>body{margin:0;line-height:20px}f{display:flex}g{display:grid}\
                      t{display:inline-table}k{display:table-caption}c{display:table-cell}\
                      r{display:table-row}w{display:contents}</style>";

fn draw(markup: &str, width: f64) -> (Scene, usize) {
    let html = format!("{STYLES}{markup}");
    let document = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&document, &|_| None);
    let calls = std::cell::Cell::new(0);
    // Fixed advances make column offsets independent of the selected typeface.
    let scene = styled::with_images(
        &document,
        &styles,
        width,
        &|text, _| text.chars().count() as f64 * 10.,
        &|_| {
            calls.set(calls.get() + 1);
            Some(Picture {
                index: 0,
                width: 14,
                height: 12,
            })
        },
    );
    (scene, calls.get())
}

fn check(scene: &Scene, expected: &[(&str, f64, f64)]) {
    let actual: Vec<_> = scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect();
    assert_eq!(actual, expected);
    for run in &scene.runs {
        assert_eq!(
            scene.hit_test(run.x + 1., run.y + 1.),
            run.link,
            "{}",
            run.text
        );
    }
}

#[test]
fn grid_rows_containing_flex_and_captions_keep_source_link_order() {
    let markup = "<g><f><a href=a style='width:30px'>A</a><w><a href=b>B</a></w></f>\
                  <t><r><c><a href=c id=cell>C</a></c></r><k><a href=d id=head>D</a></k></t></g>";
    for width in [60., 320.] {
        let (scene, _) = draw(markup, width);
        check(
            &scene,
            &[
                ("A", 0., 0.),
                ("B", 30., 0.),
                ("D", 0., 20.),
                ("C", 0., 40.),
            ],
        );
        assert_eq!(scene.links, ["a", "b", "c", "d"]);
        assert_eq!((scene.anchors["head"], scene.anchors["cell"]), (20., 40.));
        assert_eq!(scene.height, 60.);
    }
}

#[test]
fn grid_inside_flex_wraps_against_the_assigned_width() {
    let markup = "<f><g style='width:30px'><a href=a>AB CD</a><a href=b>B</a></g>\
                  <a href=c>C</a></f><div>after</div>";
    for width in [60., 320.] {
        let (scene, _) = draw(markup, width);
        check(
            &scene,
            &[
                ("AB", 0., 0.),
                ("CD", 0., 20.),
                ("B", 0., 40.),
                ("C", 30., 0.),
                ("after", 0., 60.),
            ],
        );
        assert_eq!(scene.links, ["a", "b", "c"]);
    }
}

#[test]
fn mixed_intrinsic_passes_do_not_duplicate_image_lookups() {
    // Alternate auto-sized contexts within the document depth ceiling.
    // An image serves as an observable single-use sizing input.
    for depth in [1, 4, 32] {
        let markup = format!(
            "{}<a href=target><img id=pic></a>{}",
            "<f><g><t><r><c>".repeat(depth),
            "</c></r></t></g></f>".repeat(depth)
        );
        let (scene, calls) = draw(&markup, 120.);
        assert_eq!(calls, 1, "depth {depth}");
        assert_eq!(scene.links, ["target"]);
        let y = scene.anchors["pic"] + 1.;
        assert_eq!(scene.hit_test(13., y), Some(0));
        assert_eq!(scene.hit_test(14., y), None);
    }
}
