use super::*;
use engine::{
    image::Images,
    paint::{PaintError, Painter, View},
};
use std::cell::Cell;

#[test]
fn decorated_link_tracks_each_fragment_and_reflow() {
    let source = "<div style='text-align:right'><a href=next style='padding:0 3px;background:blue'>AB CDE</a></div>";
    for (width, fragments) in [
        (60., &[(37., 0.), (27., 20.)][..]),
        (100., &[(34., 0.)][..]),
    ] {
        let scene = render(source, width);
        assert_eq!(scene.links, ["next"]);
        assert_eq!(scene.runs.len(), fragments.len());
        for &(left, top) in fragments {
            assert_eq!(scene.hit_test(left - 1., top), None);
            assert_eq!(scene.hit_test(left, top), Some(0));
            assert_eq!(scene.hit_test(width - 1., top + 19.), Some(0));
            assert_eq!(scene.hit_test(width, top), None);
        }
    }
}

#[test]
fn discarded_separator_before_forced_break_keeps_empty_inline_edges() {
    let scene = render(
        "<div style='text-align:end;white-space:pre-line'>A<a href=x style='padding:0 2px'> \t</a> \nB</div>",
        100.,
    );
    assert_eq!(scene.runs[0].x, 86.);
    assert_eq!(scene.hit_test(96., 0.), Some(0));
    assert_eq!(scene.hit_test(100., 0.), None);
    assert_eq!(scene.runs[1].x, 90.);
}

#[test]
fn aligned_alt_text_does_not_widen_a_height_only_replacement() {
    let scene = render(
        "<div style='text-align:right'><a href=x><img height=20 alt='AB'></a>C</div>",
        100.,
    );
    assert_eq!(scene.runs[0].x, 70.);
    assert_eq!(scene.link_bounds(0).unwrap().width, 20.);
    assert_eq!(scene.hit_test(89., 10.), Some(0));
    assert_eq!(scene.hit_test(90., 10.), None);
    assert_eq!(scene.runs[1].x, 90.);
}

#[test]
fn measured_text_and_decorated_pixels_recover_after_partial_paint() {
    let source = "<body style='margin:0;line-height:24px;text-align:right'><a href=x style='background:blue;padding:0 4px'>Align</a>";
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let mut painter = Painter::new().unwrap();
    let images = Images::default();
    for width in [100, 180] {
        let scene = styled::layout(&doc, &styles, width as f64, &painter.line_measure());
        let run = &scene.runs[0];
        assert_eq!(run.x + run.width + 4., width as f64);
        let view = View {
            width,
            height: 24,
            scale: 1.,
            scroll: 0.,
            focus: None,
        };
        let mut checks = 0;
        assert_eq!(
            painter.render_with_cancel(&scene, &images, view, || {
                checks += 1;
                checks == 3
            }),
            Err(PaintError::Cancelled)
        );
        let frame = painter.render(&scene, &images, view).unwrap();
        assert!(
            frame
                == Painter::new()
                    .unwrap()
                    .render(&scene, &images, view)
                    .unwrap()
        );
        assert_eq!(&frame[..4], &[255; 4]);
        assert_eq!(&frame[4 * width - 4..4 * width], &[0, 0, 255, 255]);
    }
}

#[test]
fn long_hanging_sequences_retain_hits_without_measuring_every_prefix() {
    let count = 4000;
    let source = format!(
        "<body style='margin:0;white-space:pre-wrap;text-align:right'><a href=x>A{}</a>BB",
        " ".repeat(count)
    );
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let measured = Cell::new(0);
    let scene = styled::layout(&doc, &styles, 100., &|s, _| {
        measured.set(measured.get() + s.len());
        10. * s.len() as f64
    });
    assert_eq!(scene.runs[0].x, 90.);
    assert_eq!(scene.runs[1].x, 80.);
    assert_eq!(scene.hit_test(40099., 5.), Some(0));
    assert_eq!(scene.hit_test(40100., 5.), None);
    // A whole-group measurement, one candidate and short prefix work
    // fit in three passes. Count bytes to avoid a timing threshold.
    assert!(measured.get() < 3 * count);
}
