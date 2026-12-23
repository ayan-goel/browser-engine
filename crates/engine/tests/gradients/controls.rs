use super::*;
use engine::{layout::Rect, paint::PaintError};

fn link(input: &str) -> css::Computed {
    let page = format!(
        "<main style='color:red;background:linear-gradient(currentcolor,blue)'>\
        <a href=r style='color:green;{input}'>X</a></main>"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    css::compute(&doc, &|_| None)
        .into_iter()
        .find_map(|(id, style)| {
            let html::NodeKind::Element { name, .. } = &doc.get(id)?.kind else {
                return None;
            };
            (name == "a").then_some(style)
        })
        .unwrap()
}

#[test]
fn clone_preserves_parent_color_precision_and_width_tags() {
    let source =
        link("background-image:inherit;margin:calc(12.345678901% - 2px);width:23.000000001px");
    let style = source.clone();
    drop(source);
    assert_eq!(
        style.gradient(),
        Some(css::Linear {
            start: 0xff0000ff,
            end: 0x0000ffff,
            horizontal: false
        })
    );
    assert_eq!(style.width(), css::Length::Px(23.000000001));
    assert_eq!(
        style.margin().left,
        css::Length::Calc {
            px: -2.,
            percent: 12.345678901,
            nonnegative: false
        }
    );
    assert_eq!(link("").gradient(), None);
}

#[test]
fn raw_argument_limit_and_invalid_winners_have_distinct_recovery() {
    for n in [1023, 1024, 1025] {
        let body = format!("{:n$}", "red,blue");
        let s = link(&format!(
            "background:green;background:linear-gradient({body})"
        ));
        assert_eq!(s.gradient().is_some(), n <= 1024);
        assert_eq!(s.background, if n <= 1024 { 0 } else { 0x008000ff });
    }
    let invalid = link("background:green;background:linear-gradient(var(--absent),red)");
    assert_eq!(invalid.gradient(), None);
    assert_eq!(invalid.background, 0);
}

#[test]
fn clip_applies_to_hits_without_changing_gradient_coordinates() {
    let page = b"<style>body{margin:0}a{display:block;width:4px;height:2px;\
        background:linear-gradient(to right,black,white)}</style><a href=read></a>";
    let doc = html::parse([page.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let mut scene = styled::layout(&doc, &styles, 4., &|_, _| 0.);
    let view = View {
        width: 4,
        height: 2,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    for item in &mut scene.items {
        item.clip = Some(Rect {
            x: 1.,
            y: 0.,
            width: 2.,
            height: 2.,
        });
    }
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    let pixels = painter.render(&scene, &images, view).unwrap();
    assert_eq!(
        &pixels[..16],
        &[
            255, 255, 255, 255, 96, 96, 96, 255, 159, 159, 159, 255, 255, 255, 255, 255
        ]
    );
    assert_eq!(scene.hit_test(0., 0.), None);
    assert_eq!(scene.hit_test(1., 0.), Some(0));
    scene.items.last_mut().unwrap().bounds.width = f64::NAN;
    assert_eq!(
        painter.render(&scene, &images, view),
        Err(PaintError::InvalidGeometry)
    );
}
