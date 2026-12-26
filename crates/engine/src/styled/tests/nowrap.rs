use super::*;

fn narrow(contents: &str, width: f64) -> Scene {
    render(
        &format!("<body style='margin:0;line-height:20px;white-space:nowrap'>{contents}"),
        width,
    )
}

#[test]
fn collapse_across_hidden_content_and_trim_at_forced_breaks() {
    let scene = narrow(
        "  A\t\n  <span hidden><br>hidden</span> B  <br><br> \
         <span style='white-space:pre'> C  D\n\nE</span>\n F   ",
        10.,
    );
    let rows: Vec<_> = scene.runs.iter().map(|r| (r.text.as_str(), r.y)).collect();
    assert_eq!(rows, [("A B", 0.), (" C  D", 40.), ("E F", 80.)]);
    assert_eq!(scene.height, 100.);
}

#[test]
fn nowrap_group_moves_as_one_unit_with_decoration_and_anchor() {
    let source = "<body style='margin:0;line-height:20px'>x \
        <a href=next id=group style='white-space:nowrap;padding:0 3px;background:blue'>\
        ab <b id=inner>cd</b> ef</a> z";
    // The final edge determines whether the group fits after the first word.
    for (width, x, y) in [(106., 20., 0.), (105., 0., 20.), (40., 0., 20.)] {
        let scene = render(source, width);
        assert_eq!(scene.anchors["group"], y);
        assert_eq!(scene.anchors["inner"], y);
        assert_eq!(
            scene.link_bounds(0),
            Some(Rect {
                x,
                y,
                width: 86.,
                height: 20.
            })
        );
        assert_eq!(scene.hit_test(x + 85., y + 10.), Some(0));
        assert_eq!(scene.hit_test(x + 86., y + 10.), None);
        assert_eq!(scene.runs.last().unwrap().y, y + 20.);
    }
}

#[test]
fn preserve_space_ownership_and_breaks_from_either_collapsed_space() {
    let scene = narrow("<a href=x style='padding:0 2px'>a </a>b", 10.);
    assert_eq!(scene.link_bounds(0).unwrap().width, 24.);
    assert_eq!(scene.hit_test(23., 5.), Some(0));
    assert_eq!(scene.runs.last().unwrap().x, 24.);
    assert_eq!(scene.height, 20.);
    for source in [
        "a <span style='white-space:normal'> b</span>",
        "a<span style='white-space:normal'> </span> b",
        "a<span style='white-space:normal'> b</span>",
    ] {
        let scene = narrow(source, 10.);
        assert_eq!(scene.runs[0].text, "a");
        assert_eq!(scene.runs[1].text, "b");
        assert_eq!(scene.height, 40.);
    }
    assert_eq!(
        narrow("a <span style='white-space:normal'>b</span>", 10.).height,
        20.
    );
}

#[test]
fn image_boundaries_use_the_common_ancestor_even_across_plain_spans() {
    let image = "<img id=p width=15 height=10 alt='a b'>";
    for mode in ["nowrap", "pre", "normal"] {
        let source = format!(
            "<!doctype html><body style='margin:0;line-height:20px;white-space:{mode}'>\
             <span style='white-space:normal'>a</span><span style='white-space:nowrap'>{image}</span>\
             <span style='white-space:normal'>b</span>"
        );
        let doc = parse([source.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        for loaded in [false, true] {
            let picture = Picture {
                index: 0,
                width: 15,
                height: 10,
            };
            let scene = with_images(&doc, &styles, 15., &|s, _| s.len() as f64 * 10., &|_| {
                loaded.then_some(picture)
            });
            let wraps = mode == "normal";
            let line = if wraps { 20. } else { 0. };
            assert_eq!(scene.anchors["p"], line + 10. - BELOW);
            assert_eq!(scene.runs.last().unwrap().y, if wraps { 40. } else { 0. });
            if !loaded {
                assert_eq!(scene.runs[1].text, "a b");
            }
        }
    }
}

#[test]
fn many_collapsed_words_measure_as_one_group() {
    use std::cell::Cell;
    let words = "ab   ".repeat(1300);
    let source = format!("<body style='white-space:nowrap'>{words}");
    let doc = parse([source.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let measured = Cell::new(0);
    let scene = layout(&doc, &styles, 20., &|text, _| {
        measured.set(measured.get() + text.len());
        text.len() as f64 * 10.
    });
    assert_eq!(scene.runs.len(), 1);
    assert_eq!(scene.runs[0].width, 38990.);
    // A work counter catches quadratic prefix measurement without a timing threshold.
    assert!(measured.get() <= words.len());
}

#[test]
fn closing_edges_alone_cannot_keep_leading_spaces_after_a_break() {
    let scene = narrow("<span id=t>one<br></span> two", 20.);
    assert_eq!(scene.runs[1].text, "two");
    assert_eq!(scene.runs[1].x, 0.);
}

#[test]
fn nowrap_leaves_long_words_subject_to_the_same_paint_limit() {
    use crate::image::Images;
    use crate::paint::{PaintError, Painter, View};
    let mut painter = Painter::new().unwrap();
    let view = View {
        width: 80,
        height: 40,
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    for size in [4095, 4096, 4097] {
        let word = "i".repeat(size);
        let source = format!(
            "<body style='margin:0;line-height:20px'><span style='white-space:nowrap'>{word}</span> after"
        );
        let doc = parse([source.as_bytes()], None).unwrap();
        let styles = crate::css::compute(&doc, &|_| None);
        let scene = layout(&doc, &styles, 80., &|s, f| painter.measure(s, f));
        assert_eq!(scene.runs[0].text.len(), size);
        assert_eq!(scene.runs[1].y, 20.);
        let images = Images::default();
        let frame = painter.render(&scene, &images, view);
        if size > 4096 {
            assert_eq!(frame.unwrap_err(), PaintError::InvalidGeometry);
        } else {
            assert!(frame.unwrap().iter().any(|&byte| byte != 255));
            assert_eq!(
                painter
                    .render_with_cancel(&scene, &images, view, || true)
                    .unwrap_err(),
                PaintError::Cancelled
            );
        }
    }
}

#[test]
fn block_and_inline_alt_text_use_the_computed_mode() {
    for image in [
        "<img alt='x   y'>",
        "<img width=10 alt='x   y'>",
        "<img width=10 style='display:block' alt='x   y'>",
    ] {
        let scene = narrow(image, 10.);
        assert_eq!(scene.runs.len(), 1);
        assert_eq!(scene.runs[0].text, "x y");
        assert_eq!(scene.height, 20.);
    }
}
