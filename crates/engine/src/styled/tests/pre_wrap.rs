use super::*;

mod replay;

fn rows(contents: &str, width: f64) -> Scene {
    render(
        &format!("<body style='margin:0;line-height:20px;white-space:pre-wrap'>{contents}"),
        width,
    )
}

fn positions(scene: &Scene) -> Vec<(&str, f64, f64)> {
    scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect()
}

#[test]
fn spaces_hang_for_fit_but_keep_their_full_width() {
    for end in ["", "\n", "<br>"] {
        let text = format!("a  b    {end}");
        let exact = rows(&text, 40.);
        assert_eq!(positions(&exact), [("a  b    ", 0., 0.)]);
        assert_eq!(exact.runs[0].width, 80.);
        let narrow = rows(&text, 39.);
        assert_eq!(positions(&narrow), [("a  ", 0., 0.), ("b    ", 0., 20.)]);
        assert_eq!(narrow.height, 40.);
    }
}

#[test]
fn leading_whitespace_and_empty_lines_survive_normalization() {
    let scene = rows("  A  \r\n \r\n\n   \r", 20.);
    assert_eq!(
        positions(&scene),
        [
            ("  ", 0., 0.),
            ("A  ", 0., 20.),
            (" ", 0., 40.),
            ("   ", 0., 80.)
        ]
    );
    assert_eq!(scene.height, 100.);
}

#[test]
fn a_sequence_crosses_styled_inlines_and_keeps_hanging_link_hits() {
    let scene = rows(
        "<a id=a href=x style='padding:0 3px;background:blue'>A \
         <b id=b style='padding:0 2px'>  </b><i hidden>bad</i> B</a>C",
        23.,
    );
    assert_eq!(
        positions(&scene),
        [
            ("A ", 3., 0.),
            ("  ", 25., 0.),
            (" ", 47., 0.),
            ("B", 0., 20.),
            ("C", 13., 20.)
        ]
    );
    assert_eq!(scene.anchors["b"], 0.);
    for (y, end) in [(10., 57.), (30., 13.)] {
        assert_eq!(scene.hit_test(end - 1., y), Some(0));
        assert_eq!(scene.hit_test(end, y), None);
    }
}

#[test]
fn a_closing_edge_counts_but_cannot_split_off_from_preserved_spaces() {
    let link = "A <a href=x id=t style='padding:0 2px'>B   </a>C";
    for (width, y) in [(34., 0.), (33., 20.)] {
        let scene = rows(link, width);
        assert_eq!(scene.anchors["t"], y);
        assert_eq!(scene.link_bounds(0).unwrap().width, 44.);
        assert_eq!(scene.runs.last().unwrap().y, y + 20.);
    }
}

#[test]
fn overrides_and_collapsed_separators_keep_their_own_break_rules() {
    let scene = rows("A  <span style='white-space:nowrap'>B   C</span>  D", 30.);
    assert_eq!(
        positions(&scene),
        [("A  ", 0., 0.), ("B C  ", 0., 20.), ("D", 0., 40.)]
    );
    let mixed = render(
        "<body style='margin:0;line-height:20px;white-space:nowrap'>A\
        <span style='white-space:preserve'>  </span>B  C",
        20.,
    );
    assert_eq!(positions(&mixed), [("A  ", 0., 0.), ("B C", 0., 20.)]);
    let normal = rows("A<span style='white-space:normal'>  </span>B  C", 19.);
    assert_eq!(
        positions(&normal),
        [("A", 0., 0.), ("B  ", 0., 20.), ("C", 0., 40.)]
    );
}

#[test]
fn atomic_images_break_at_wrapping_ancestors_and_keep_link_geometry() {
    for (mode, y) in [("pre-wrap", 20.), ("nowrap", 0.)] {
        let source = format!(
            "<!doctype html><body style='margin:0;line-height:20px;white-space:{mode}'>\
            <span style='white-space:pre-wrap'>A</span>\
            <a href=x style='padding:0 2px;white-space:nowrap'>\
            <img width=12 height=10 id=pic></a>B"
        );
        let doc = parse([source.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        for loaded in [false, true] {
            let picture = Picture {
                index: 0,
                width: 12,
                height: 10,
            };
            let scene = with_images(&doc, &styles, 16., &|s, _| s.len() as f64 * 10., &|_| {
                loaded.then_some(picture)
            });
            assert_eq!(scene.anchors["pic"], y + 10. - BELOW);
            assert_eq!(scene.runs.last().unwrap().y, 2. * y);
            let x = if y > 0. { 0. } else { 10. };
            assert_eq!(scene.hit_test(x + 15., y + 12.), Some(0));
            assert_eq!(scene.hit_test(x + 16., y + 12.), None);
        }
    }
    let alt = rows("<img alt='a   b'>", 20.);
    assert_eq!(positions(&alt), [("a   ", 0., 0.), ("b", 0., 20.)]);
}

#[test]
fn preserved_tabs_use_block_stops_after_padding_and_soft_wraps() {
    for (pad, expected) in [(5., 80.), (6., 160.)] {
        let scene = rows(
            &format!("<a href=x style='padding-left:{pad}px'>1234567\tX</a>"),
            200.,
        );
        assert_eq!(scene.runs.last().unwrap().x, expected);
        assert_eq!(scene.hit_test(expected - 1., 10.), Some(0));
    }
    let scene = rows("A B\t \tD", 29.);
    let last = scene.runs.last().unwrap();
    assert_eq!((last.text.as_str(), last.x, last.y), ("D", 0., 40.));
    assert_eq!(scene.runs[1].text, "B");
    let tab = &scene.runs[2];
    assert_eq!((tab.x, tab.width, tab.y), (10., 70., 20.));
    let source = "<body style='margin:0 7px;font-size:10px;white-space:pre-wrap'>\
        <span style='font-size:20px'>A\tB</span>";
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let scene = layout(&doc, &styles, 300., &|s, f| s.len() as f64 * f.size);
    assert_eq!(scene.runs.last().unwrap().x, 87.);
}

#[test]
fn missing_image_width_includes_all_runs_displaced_by_tabs() {
    let scene = rows("<a href=alt><img height=20 alt='A\tB'></a>C", 120.);
    assert_eq!(scene.link_bounds(0).unwrap().width, 90.);
    assert_eq!(scene.runs.last().unwrap().x, 90.);
    assert_eq!(scene.height, 20. + BELOW);
}

#[test]
fn a_tab_after_a_block_restores_the_outer_stops() {
    let source = "<body style='margin:0;font-size:10px;white-space:pre-wrap'>\
        <div style='font-size:5px'>\tA</div>\tB\n\t\tC";
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let scene = layout(&doc, &styles, 300., &|s, f| s.len() as f64 * f.size);
    let starts: Vec<_> = scene
        .runs
        .iter()
        .filter(|r| !r.text.trim().is_empty())
        .map(|r| r.x)
        .collect();
    assert_eq!(starts, [40., 80., 160.]);
}

#[test]
fn a_pre_child_can_continue_a_preserved_sequence_without_a_break() {
    let scene = rows("A  <span style='white-space:pre'> B</span>", 10.);
    assert_eq!(positions(&scene), [("A   B", 0., 0.)]);
}
