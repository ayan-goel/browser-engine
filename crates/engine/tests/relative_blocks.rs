//! Use explicit bounds so all offsets and half-open hits can be checked
//! independently of typeface metrics and output density.
use engine::{css, html, layout::Scene, styled};

fn layout(body: &str) -> Scene {
    let page = format!(
        "<!doctype html><style>html{{font-size:16px}}body{{margin:0;font:10px/10px serif}}\
        a{{display:block;width:40px;height:20px;background:blue}}</style>{body}"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 200., &|s, _| s.len() as f64 * 6.)
}

#[test]
fn opposite_sides_percentages_and_resets_keep_the_original_slot() {
    for (rule, x, y) in [
        ("left:12px;top:5px", 12., 5.),
        ("right:-5px;bottom:2px", 5., -2.),
        ("left:10%;top:25%", 20., 25.),
        ("right:20%;bottom:10%", -40., -10.),
        ("top:1em;left:2rem", 32., 10.),
        ("inset:10% 2px 7px 4%", 8., 10.),
        ("inset:4px auto 1px 2px;left:auto;right:6px", -6., 4.),
        ("inset:1px 2px 3px", 2., 1.),
        ("inset:3px 4px", 4., 3.),
        ("inset:7px", 7., 7.),
        ("left:calc(50% - 6px);top:calc(10% + 1px)", 94., 11.),
        ("inset:2px;inset:1px 2px 3px 4px 5px", 2., 2.),
        ("left:3px!important;inset:7px;top:initial", 3., -7.),
        ("left:7px;left:unset;top:revert", 0., 0.),
        ("inset:8px;position:static", 0., 0.),
        ("left:var(--x);--x:5px;top:4px", 5., 4.),
    ] {
        let page = format!(
            "<section style='height:100px'><a href=m id=m style='position:relative;{rule}'>\
            <span id=n>one</span></a><a href=s id=s>two</a></section>"
        );
        let scene = layout(&page);
        let rect = scene.link_bounds(0).unwrap();
        assert_eq!((rect.x, rect.y), (x, y), "{rule}");
        assert_eq!((scene.runs[0].x, scene.runs[0].y), (x, y), "{rule}");
        assert_eq!((scene.anchors["m"], scene.anchors["n"]), (y, y), "{rule}");
        assert_eq!((scene.anchors["s"], scene.runs[1].y), (20., 20.), "{rule}");
        assert_eq!(scene.links, ["m", "s"]);
        assert_eq!(scene.hit_test(x + 1., y + 1.), Some(0), "{rule}");
    }
}

#[test]
fn relative_layers_beat_static_siblings_and_respect_z_index() {
    let scene = layout(
        "<a href=a style='position:relative;top:40px;z-index:2'></a>\
        <a href=b style='position:relative;top:20px;left:10px'></a>\
        <a href=c style='width:60px'></a>",
    );
    assert_eq!(scene.height, 60.);
    for (x, hit) in [(1., 0), (39., 0), (40., 1), (49., 1), (50., 2)] {
        assert_eq!(scene.hit_test(x, 45.), Some(hit));
    }
    assert_eq!(scene.hit_test(1., 1.), None);
}

#[test]
fn nested_offsets_combine_before_the_parent_clip() {
    let scene = layout(
        "<div style='width:50px;height:30px;overflow:hidden'>\
        <div style='position:relative;left:20px;top:10px'>\
        <a id=n href=m style='position:relative;left:10px;top:5px'>x</a></div></div>",
    );
    let visible = scene.link_bounds(0).unwrap();
    assert_eq!(
        (visible.x, visible.y, visible.width, visible.height),
        (30., 15., 20., 15.)
    );
    assert_eq!(scene.anchors["n"], 15.);
    assert_eq!(scene.hit_test(49., 29.), Some(0));
    assert_eq!(scene.hit_test(50., 29.), None);
    assert_eq!(scene.height, 30.);
}

#[test]
fn translation_follows_transforms_and_fixed_flow_slots() {
    let scene = layout(
        "<div style='height:10px'></div>\
      <a href=shift style='position:relative;left:12px;top:40px;transform:translateX(25%)'>x</a>\
      <a id=last href=still></a>",
    );
    let rect = scene.link_bounds(0).unwrap();
    assert_eq!((rect.x, rect.y), (22., 50.));
    assert_eq!(scene.anchors["last"], 30.);
    assert_eq!(scene.height, 70.);
    assert_eq!(scene.hit_test_scrolled(23., 31., 20.), Some(0));
}

#[test]
fn auto_inset_descendants_follow_only_their_own_relative_parent() {
    let scene = layout(
        "<a href=first style='position:absolute'></a>\
         <div style='position:relative;top:50px;left:20px'>\
         <a href=nested style='position:absolute'></a></div>",
    );
    let first = scene.link_bounds(0).unwrap();
    let nested = scene.link_bounds(1).unwrap();
    assert_eq!((first.x, first.y), (0., 0.));
    assert_eq!((nested.x, nested.y), (20., 50.));
}

#[test]
fn unknown_percentages_and_oversized_offsets_are_bounded() {
    for (offset, expected) in [
        ("top:10%", 0.),
        ("top:16777215px", 16777215.),
        ("top:16777216px", 16777216.),
        ("top:16777217px", 16777216.),
        ("bottom:1e300px", -16777216.),
        ("top:8px;top:var(--missing)", 0.),
        ("top:5px;top:12px auto", 5.),
    ] {
        let scene = layout(&format!(
            "<a id=m href=next style='position:relative;{offset}'></a>"
        ));
        assert_eq!(scene.anchors["m"], expected, "{offset}");
    }
}
