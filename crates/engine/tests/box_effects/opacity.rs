//! Expected colors are mixed by hand over the white page. At 0.2 red gives
//! #ffcccc and black gives #cccccc.
use super::{Case, HEIGHT, WIDTH, pixels, render, view};
use engine::{image::Images, layout::Paint, paint::*};

macro_rules! case {
    ($name:literal, $effect:literal, $plain:literal) => {
        Case {
            name: $name,
            effect: $effect,
            plain: $plain,
        }
    };
}

pub(super) const CASES: &[Case] = &[
    case!(
        "block",
        "<i style='opacity:.2'></i>",
        "<i style='background:#fcc'></i>"
    ),
    case!(
        "percentage",
        "<i style='opacity:20%'></i>",
        "<i style='background:#fcc'></i>"
    ),
    case!(
        "zero",
        "<a href=x style='display:flow-root;opacity:0'><i></i></a>",
        "<a href=x style='display:flow-root'><i style='background:none'></i></a>"
    ),
    case!(
        "clamped",
        "<i style='opacity:7'></i><b style='opacity:-1'></b>",
        "<i></i><b style='background:none'></b>"
    ),
    // The child covers its parent before the group fades. Fading each item
    // on its own would leave red showing through black.
    case!(
        "overlap",
        "<i style='opacity:.2;height:30px'><b></b></i>",
        "<i style='background:#fcc;height:30px'><b style='background:#ccc'></b></i>"
    ),
    case!(
        "nested",
        "<i style='opacity:.4;background:none'><b style='opacity:.2'></b></i>",
        "<b style='background:#ebebeb'></b>"
    ),
    case!(
        "over content",
        "<i></i><b style='opacity:.2;margin-top:-10px'></b>",
        "<i></i><b style='margin-top:-10px;background:linear-gradient(#c00,#c00);height:10px'></b>\
         <b style='background:#ccc;height:10px'></b>"
    ),
    case!(
        "inline-block",
        "a<span style='opacity:.2;display:inline-block;width:10px;height:10px;background:red'></span>",
        "a<span style='display:inline-block;width:10px;height:10px;background:#fcc'></span>"
    ),
    case!(
        "inline box",
        "<span style='opacity:.2;background:red;padding:0 10px'></span>",
        "<span style='background:#fcc;padding:0 10px'></span>"
    ),
    case!(
        "float",
        "<b style='opacity:.2;float:left'></b>",
        "<b style='background:#ccc;float:left'></b>"
    ),
    // The float leaves its short parent, but not its parent's group.
    case!(
        "escaping float",
        "<div style='opacity:.2'><b style='float:left'></b></div><p>word</p>",
        "<div><b style='float:left;background:#ccc'></b></div><p>word</p>"
    ),
    case!(
        "faded flex item",
        "<div style='display:flex'><i style='opacity:.2'></i><b></b></div>",
        "<div style='display:flex'><i style='background:#fcc'></i><b></b></div>"
    ),
    case!(
        "only flex item",
        "<div style='display:flex'><i style='opacity:.2'><b style='height:5px'></b></i></div>",
        "<div style='display:flex'><i style='background:#fcc'><b style='height:5px;background:#ccc'></b></i></div>"
    ),
    case!(
        "aligned flex items",
        "<div style='display:flex;align-items:end;height:40px'><i style='opacity:.2'></i><b></b></div>",
        "<div style='display:flex;align-items:end;height:40px'><i style='background:#fcc'></i><b></b></div>"
    ),
    case!(
        "column items",
        "<div style='display:flex;flex-direction:column'><i style='opacity:.2'></i><b></b></div>",
        "<div style='display:flex;flex-direction:column'><i style='background:#fcc'></i><b></b></div>"
    ),
    case!(
        "grid item",
        "<div style='display:grid;gap:5px'><i style='opacity:.2'></i><b></b></div>",
        "<div style='display:grid;gap:5px'><i style='background:#fcc'></i><b></b></div>"
    ),
    case!(
        "explicit grid items",
        "<div style='display:grid;grid-template-columns:50px 50px;gap:5px'>\
         <i style='opacity:.2'><b style='height:5px'></b></i><b></b></div>",
        "<div style='display:grid;grid-template-columns:50px 50px;gap:5px'>\
         <i style='background:#fcc'><b style='height:5px;background:#ccc'></b></i><b></b></div>"
    ),
    case!(
        "table",
        "<div style='display:table;opacity:.2;background:red'><b></b></div>",
        "<div style='display:table;background:#fcc'><b style='background:#ccc'></b></div>"
    ),
    case!(
        "clipped",
        "<div style='opacity:.2;overflow:hidden;width:20px;height:10px'><b></b></div>",
        "<div style='overflow:hidden;width:20px;height:10px'><b style='background:#ccc'></b></div>"
    ),
    case!(
        "transformed",
        "<b style='opacity:.2;transform:translate(10px,5px)'></b>",
        "<b style='background:#ccc;transform:translate(10px,5px)'></b>"
    ),
    case!(
        "positioned",
        "<b style='opacity:.2;position:absolute'></b>",
        "<b style='background:#ccc;position:absolute'></b>"
    ),
    case!(
        "positioned descendant",
        "<div style='opacity:.4'><b style='opacity:.5;position:absolute'></b></div>",
        "<b style='background:#ccc;position:absolute'></b>"
    ),
    case!(
        "sticky",
        "<div style='opacity:.4;height:90px'><b style='opacity:.5;position:sticky;top:10px'></b></div>",
        "<div style='height:90px'><b style='background:#ccc;position:sticky;top:10px'></b></div>"
    ),
    case!(
        "faded control",
        "<input type=checkbox style='opacity:.2;background:red;color:red;border:0'>",
        "<input type=checkbox style='background:#fcc;color:#fcc;border:0'>"
    ),
    case!(
        "no box",
        "<div style='display:contents;opacity:.2'><i></i></div>",
        "<i></i>"
    ),
];

#[test]
fn values_clamp_and_unsupported_ones_leave_the_earlier_declaration() {
    for (value, alpha) in [
        ("0.5", Some(128)),
        ("50%", Some(128)),
        ("1e-9", Some(0)),
        ("-3", Some(0)),
        ("1", None),
        ("2", None),
        ("100%", None),
        ("initial", None),
        ("unset", None),
        ("inherit", Some(51)),
        ("half", Some(204)),
        ("0.5px", Some(204)),
        ("0.5 0.5", Some(204)),
        ("calc(0.25 * 2)", Some(128)),
        ("", Some(204)),
    ] {
        let scene = render(&format!(
            "<div style='opacity:.2'><i style='opacity:.8;opacity:{value}'></i></div>"
        ));
        let groups: Vec<_> = scene
            .items
            .iter()
            .filter_map(|item| match item.paint {
                Paint::Group { alpha } => Some(alpha),
                _ => None,
            })
            .collect();
        assert_eq!(groups[0], 51);
        assert_eq!(groups.get(1).copied(), alpha, "{value}");
        let ends = scene.items.iter().filter(|i| i.paint == Paint::GroupEnd);
        assert_eq!(ends.count(), groups.len());
    }
    assert!(render("<i></i>").items.iter().all(|i| i.bounds.width > 0.));
}

#[test]
fn a_faded_link_keeps_its_text_and_hits() {
    let scene = render("<a href=x style='opacity:0'>go</a>");
    assert_eq!((scene.runs[0].text.as_str(), scene.links.len()), ("go", 1));
    assert_eq!(scene.hit_test(5., 10.), Some(0));
    assert!(pixels(&scene).iter().all(|&c| c == 255));
}

#[test]
fn windows_join_inside_a_faded_group() {
    let scene = render(
        "<div style='opacity:.6;background:linear-gradient(red,blue);height:100px'>\
         <p style='font-size:30px;line-height:12px'>Agj<br>Agj<br>Agj</p>\
         <i style='opacity:.3;border-radius:9px'></i></div>",
    );
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let whole = painter.render(&scene, &images, view(1.5, 0.)).unwrap();
    let mut joined = Vec::new();
    for top in 0..180 {
        let mut row = view(1.5, 0.);
        row.height = 1;
        joined.extend(painter.render_window(&scene, &images, row, top).unwrap());
    }
    assert!(whole == joined);
    // A stopped frame never publishes a half-faded group.
    let mut polls = 0;
    let stop = painter.render_with_cancel(&scene, &images, view(1.5, 0.), || {
        polls += 1;
        polls > 4
    });
    assert_eq!(stop, Err(PaintError::Cancelled));
    assert!(painter.render(&scene, &images, view(1.5, 0.)).unwrap() == whole);
}

#[test]
fn depth_and_area_limits_refuse_before_mixing() {
    let paint = |page: &str| {
        let mut painter = Painter::new().unwrap();
        painter.render(&render(page), &Images::default(), view(1., 0.))
    };
    let nested = |n: usize| {
        let open = "<div style='opacity:.9'>".repeat(n);
        paint(&format!("{open}<i></i>"))
    };
    assert!(nested(16).is_ok());
    assert_eq!(nested(17), Err(PaintError::Limit));
    // Sixteen full frames of mixing fit. Overlap is what repeats the area.
    let stacked = |n: usize, top: usize| {
        let layer = format!(
            "<div style='opacity:.9;background:red;height:{HEIGHT}px;margin-bottom:-{HEIGHT}px'></div>"
        );
        paint(&format!(
            "<p style='height:{top}px'></p>{}",
            layer.repeat(n)
        ))
    };
    assert!(stacked(16, 0).is_ok());
    assert_eq!(stacked(17, 0), Err(PaintError::Limit));
    // Groups outside the window cost nothing.
    assert!(stacked(100, HEIGHT).unwrap().iter().all(|&c| c == 255));
    assert_eq!(WIDTH * HEIGHT * 4, stacked(1, 0).unwrap().len());
}
