//! Cost, links and labels of drawings.
use super::*;
use engine::html::NodeKind;

fn blanks(scene: &Scene) -> Vec<(engine::layout::Rect, Option<usize>)> {
    let items = scene.items.iter();
    items
        .filter(|item| matches!(item.paint, Paint::Blank { .. }))
        .map(|item| (item.bounds, item.link))
        .collect()
}

#[test]
fn a_large_drawing_costs_one_item_and_a_bounded_number_of_styles() {
    let page = |shapes: usize| {
        let shapes = "<g><path d='M0 0h9' class=a style='fill:red'/></g>".repeat(shapes);
        format!(
            "<!doctype html><style>path{{fill:blue}}</style><p>A<svg width=20 height=10>{shapes}</svg>B"
        )
    };
    let (small, large) = (page(1), page(30_000));
    let count = |html: &str| {
        let doc = parse([html.as_bytes()], None).unwrap();
        (
            css::compute(&doc, &|_| None).len(),
            render(html, 240.).items.len(),
        )
    };
    // A rule may color the parts of a drawing. Past the limit they keep the
    // colors of their own attributes.
    let ((few, items), (many, same)) = (count(&small), count(&large));
    assert_eq!(items, same);
    assert_eq!((few, many), (7, 10_006));
    assert!(observe(&small, 240) == observe(&large, 240));
}

#[test]
fn a_linked_drawing_can_be_hit() {
    let html = "<!doctype html><style>body{margin:0}</style><a href=x><svg width=20 height=30><title>Go</title></svg></a><a href=y><svg width=0 height=30></svg></a>";
    let scene = render(html, 240.);
    assert_eq!(scene.links, ["x"]);
    assert_eq!(
        (scene.hit_test(19., 29.), scene.hit_test(21., 29.)),
        (Some(0), None)
    );
    assert_eq!(blanks(&scene).len(), 1);
}

#[test]
fn a_blank_item_names_the_drawing_it_stands_for() {
    let html = "<!doctype html><svg><title>One</title></svg><iframe></iframe><main style='display:flex'><svg><title>Two</title></svg></main>";
    let doc = parse([html.as_bytes()], None).unwrap();
    let scene = styled::layout(&doc, &css::compute(&doc, &|_| None), 640., &|_, _| 1.);
    let nodes = scene.items.iter().filter_map(|item| match item.paint {
        Paint::Blank { node } => Some(doc.label(node)),
        _ => None,
    });
    assert_eq!(
        nodes.collect::<Vec<_>>(),
        [Some("One".into()), None, Some("Two".into())]
    );
}

#[test]
fn no_foreign_element_receives_a_style() {
    let html = "<svg><a href=x><style>*{color:red}</style><foreignObject><p>1</p></foreignObject></a></svg><math><style>*{color:red}</style><mi>x</mi></math>";
    let doc = parse([html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let mut names: Vec<_> = styles
        .keys()
        .map(|id| match &doc.get(*id).unwrap().kind {
            NodeKind::Element { name, .. } => name.as_str(),
            _ => panic!("only elements have styles"),
        })
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["body", "head", "html", "math", "mi", "svg"]);
    assert!(styles.values().all(|style| style.color == 0x000000ff));
}

#[test]
fn hostile_drawings_stay_finite() {
    for size in ["1e999", "99999999999999999999", "1e308in", "0"] {
        for view in [
            "0 0 1e-300 1e300",
            "0 0 1e300 1e-300",
            "0 0 0 0",
            "nan nan nan nan",
        ] {
            let html = format!(
                "<svg width={size} viewBox='{view}'></svg><svg height={size} viewBox='{view}'></svg><svg viewBox='{view}'></svg><p>A"
            );
            let scene = render(&html, 240.);
            assert!(scene.height.is_finite());
            for (b, _) in blanks(&scene) {
                assert!([b.x, b.y, b.width, b.height].iter().all(|n| n.is_finite()));
            }
        }
    }
}
