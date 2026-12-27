use engine::{css, html, layout::Scene, styled};

fn render(body: &str) -> Scene {
    let page = format!(
        "<!doctype html><style>body{{margin:0}}a{{display:block;background:red}}</style>{body}"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 240., &|s, _| s.len() as f64 * 5.)
}

#[test]
fn a_single_map_resizes_both_axes_and_the_next_anchor() {
    let page =
        b"<!doctype html><style>html{font-size:16px}body{margin:0}main{height:100px;--gap:1rem}\
        a{display:block;font-size:10px;background:blue;box-sizing:border-box;padding:4px;\
        border:2px solid;inline-size:calc(75% - var(--gap));block-size:calc(50% + 1em)}</style>\
        <main><a href=x></a><div id=after></div></main>";
    let doc = html::parse([page.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    // The narrowest width reaches the border and padding floor.
    for (width, expected) in [(16., 12.), (160., 104.), (320., 224.)] {
        let scene = styled::layout(&doc, &styles, width, &|_, _| 0.);
        let r = scene.link_bounds(0).unwrap();
        assert_eq!((r.width, r.height), (expected, 60.));
        assert_eq!(scene.anchors["after"], 60.);
        assert_eq!(scene.hit_test(expected - 1., 59.), Some(0));
        assert_eq!(scene.hit_test(expected, 59.), None);
    }
}

#[test]
fn cancelled_percentages_still_need_a_height_basis() {
    for (sum, expected) in [
        ("10px", 10.),
        ("0% + 10px", 4.),
        ("20% - 20% + 10px", 4.),
        ("var(--part) + 10px", 4.),
        ("50% + 10px", 4.),
    ] {
        let scene = render(&format!(
            "<section style='--part:0%'><a href=x style='height:calc({sum})'>\
            <div style='height:4px'></div></a></section>"
        ));
        assert_eq!(scene.link_bounds(0).unwrap().height, expected, "{sum}");
    }
}

#[test]
fn stretched_items_reflow_percentage_children_after_the_line_settles() {
    for display in ["flex", "grid"] {
        let scene = render(&format!(
            "<main style='display:{display};grid-template-columns:120px 120px'>\
            <section style='width:120px'><a href=x style='width:calc(100% - 8px);height:calc(50% - 4px)'></a></section>\
            <div style='height:80px;width:120px'></div></main>"
        ));
        let r = scene.link_bounds(0).unwrap();
        assert_eq!((r.width, r.height), (112., 36.), "{display}");
    }
}

#[test]
fn an_overlay_uses_its_owner_and_limits_after_resolving_the_sum() {
    let scene = render(
        "<section style='position:relative;width:160px;height:80px;padding:10px'>\
        <a href=x style='position:absolute;right:8px;bottom:2px;width:calc(100% - 20px);\
        max-width:130px;height:calc(10% - 20px);min-height:5px'></a></section>",
    );
    let r = scene.link_bounds(0).unwrap();
    assert_eq!((r.x, r.y, r.width, r.height), (42., 93., 130., 5.));
}
