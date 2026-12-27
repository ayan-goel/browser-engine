//! A relative card keeps its slot while its padding box moves with the paint.
use engine::{
    css, html,
    layout::{Rect, Scene},
    styled,
};

fn layout(parent: &str, body: &str) -> Scene {
    let page = format!(
        "<!doctype html><style>body{{margin:0;font:10px/10px serif}}\
        main{{width:200px;{parent}}}section{{position:relative}}\
        a{{display:block;background:blue}}.badge{{position:absolute;\
        bottom:3px;right:5px;width:20px;height:10px}}</style><main>{body}</main>"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    styled::layout(&doc, &styles, 240., &|s, _| s.chars().count() as f64 * 5.)
}

fn bounds(scene: &Scene, index: usize) -> [f64; 4] {
    let Rect {
        x,
        y,
        width,
        height,
    } = scene.link_bounds(index).unwrap();
    [x, y, width, height]
}

#[test]
fn stretched_flex_cards_place_badges_inside_the_border() {
    let scene = layout(
        "display:flex;height:80px",
        "<section id=card style='width:70px;border:2px solid;padding:4px;margin:5px;left:10%;top:25%'>\
        <a href=x class=badge>Tag</a></section><a href=s style='width:50px'></a>",
    );
    assert_eq!(bounds(&scene, 0), [80., 80., 20., 10.]);
    assert_eq!(scene.anchors["card"], 25.);
    assert_eq!(bounds(&scene, 1), [92., 0., 50., 80.]);
}

#[test]
fn a_zero_offset_still_establishes_a_containing_box() {
    for parent in ["display:flex", "display:grid"] {
        let scene = layout(
            parent,
            "<section style='width:70px;height:50px'><a href=x class=badge></a></section>",
        );
        assert_eq!(bounds(&scene, 0), [45., 37., 20., 10.], "{parent}");
    }
}

#[test]
fn reordered_wrapped_items_keep_their_text_and_hit_areas() {
    let scene = layout(
        "display:flex;flex-wrap:wrap-reverse;height:100px",
        "<a href=x id=card style='order:1;position:relative;left:5px;top:7px;width:120px'>A</a>\
         <a href=y style='width:120px'>B</a>",
    );
    assert_eq!(scene.anchors["card"], 7.);
    assert_eq!(bounds(&scene, 0), [5., 7., 120., 50.]);
    assert_eq!(bounds(&scene, 1), [0., 50., 120., 50.]);
    assert_eq!((scene.runs[0].x, scene.runs[0].y), (5., 7.));
    assert_eq!(scene.runs[1].y, 50.);
}

#[test]
fn reversed_columns_apply_offsets_after_sizing() {
    let scene = layout(
        "display:flex;flex-direction:column-reverse;height:120px",
        "<section style='flex:1;right:5%;bottom:10%'><a href=x class=badge></a></section>\
         <a href=s style='height:40px'></a>",
    );
    assert_eq!(bounds(&scene, 0), [165., 95., 20., 10.]);
    assert_eq!(bounds(&scene, 1), [0., 0., 200., 40.]);
}

#[test]
fn grid_percentages_use_the_spanned_area() {
    let scene = layout(
        "display:grid;grid-template-columns:40px 60px 80px;grid-template-rows:20px 60px;gap:10px",
        "<section id=card style='grid-column:2 / 4;grid-row:2;left:10%;top:25%'>\
         <a href=x class=badge></a></section>",
    );
    assert_eq!(scene.anchors["card"], 45.);
    assert_eq!(bounds(&scene, 0), [190., 92., 20., 10.]);
}

#[test]
fn clipped_cards_move_content_and_badges_but_leave_fixed_links_alone() {
    for parent in ["display:flex", "display:grid"] {
        let scene = layout(
            parent,
            "<section style='width:60px;height:30px;left:10px;top:5px;overflow:hidden'>\
             <a href=wide style='width:100px;height:80px'></a>\
             <a href=x class=badge style='right:-5px'></a>\
             <a href=f style='position:fixed;left:150px;top:9px;width:20px;height:10px'></a></section>",
        );
        assert_eq!(bounds(&scene, 0), [10., 5., 60., 30.]);
        assert_eq!(bounds(&scene, 1), [55., 22., 15., 10.]);
        assert_eq!(bounds(&scene, 2), [150., 9., 20., 10.]);
        assert_eq!(scene.height, 35.);
    }
}
