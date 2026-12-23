use super::*;
use engine::{
    image::Images,
    paint::{PaintError, Painter, View},
};
use std::cell::Cell;

#[test]
fn aligned_link_slices_keep_first_and_last_padding_and_reverse_hits() {
    let source = "<div style='text-align:end;overflow-wrap:anywhere'><a href=x id=go style='padding:0 5px;background:red'>ABCDE</a></div>";
    for (width, lefts) in [(30., &[5., 10., 15.][..]), (60., &[0.][..])] {
        let scene = render(source, width);
        assert_eq!(scene.anchors["go"], 0.);
        assert_eq!(scene.links, ["x"]);
        assert_eq!(scene.runs.len(), lefts.len());
        for (index, &left) in lefts.iter().enumerate() {
            let top = 20. * index as f64;
            assert_eq!(scene.hit_test(left - 0.5, top), None);
            assert_eq!(scene.hit_test(left, top), Some(0));
            assert_eq!(scene.hit_test(width - 0.5, top + 19.), Some(0));
            assert_eq!(scene.hit_test(width, top), None);
        }
    }
}

#[test]
fn table_minimum_and_preferred_are_distinct_from_used_line_width() {
    for (value, lines) in [("normal", 1), ("anywhere", 3), ("break-word", 1)] {
        let source = format!(
            "<div style='display:table;overflow-wrap:{value}'><span style='display:table-cell'>1234567</span></div>"
        );
        assert_eq!(render(&source, 30.).runs.len(), lines, "{value}");
        assert_eq!(render(&source, 100.).runs[0].text, "1234567");
        let fixed = format!(
            "<span style='display:inline-block;width:30px;overflow-wrap:{value}'>1234567</span>"
        );
        assert_eq!(
            render(&fixed, 100.).runs.len(),
            if value == "normal" { 1 } else { 3 }
        );
    }
}

#[test]
fn no_emergency_inside_a_child_that_forbids_wrapping() {
    for mode in ["nowrap", "pre", "preserve-breaks nowrap"] {
        let source = format!(
            "<div style='overflow-wrap:anywhere'>A <b style='white-space:{mode}'>BCDEF</b> GHIJ</div>"
        );
        let scene = render(&source, 30.);
        let text: Vec<_> = scene.runs.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(text, ["A", "BCDEF", "GHI", "J"]);
    }
}

#[test]
fn bounded_measured_bytes_for_wide_and_single_cluster_lines() {
    let input = format!(
        "<body style='margin:0;overflow-wrap:anywhere'>{}",
        "X".repeat(4096)
    );
    let doc = parse([input.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    for count in [1, 3, 127, 2049, 4095] {
        let work = Cell::new(0);
        let scene = styled::layout(&doc, &styles, 10. * count as f64, &|text, _| {
            work.set(work.get() + text.len());
            10. * text.len() as f64
        });
        assert_eq!(scene.runs.len(), 4096usize.div_ceil(count));
        assert_eq!(scene.runs[0].text.len(), count);
        // Two logarithmic searches and complete-run validation leave room
        // for 32 passes. Scanning each prefix or suffix exceeds that bound.
        eprintln!("capacity {count}: {} measured bytes", work.get());
        assert!(work.get() <= 32 * 4096);
    }
}

#[test]
fn positioned_clusters_and_kerning_match_explicit_lines_after_cancellation() {
    let images = Images::default();
    let mut painter = Painter::new().unwrap();
    let source = |text: &str| {
        format!(
            "<body style='margin:0;overflow-wrap:break-word;line-height:24px'><a href=x>{text}</a>"
        )
    };
    let layout = |text: &str, width: f64| {
        let input = source(text);
        let doc = parse([input.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| None);
        styled::layout(&doc, &styles, width, &painter.line_measure())
    };
    let pair = layout("AV", 100.).runs[0].width;
    assert!(pair < layout("A", 100.).runs[0].width + layout("V", 100.).runs[0].width);
    let scene = layout("AVe\u{301}\u{302}AV", pair);
    let expected = layout("AV<br>e\u{301}\u{302}A<br>V", 100.);
    assert_eq!(scene.runs, expected.runs);
    let view = View {
        width: 80,
        height: 72,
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
    assert!(
        painter.render(&scene, &images, view).unwrap()
            == Painter::new()
                .unwrap()
                .render(&expected, &images, view)
                .unwrap()
    );
}

#[test]
fn full_float_exclusion_clears_before_selecting_the_next_slice() {
    let scene = render(
        "<div style='overflow-wrap:anywhere'><i style='float:left;width:30px;height:20px'></i>ABCDE</div>",
        30.,
    );
    let runs: Vec<_> = scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect();
    assert_eq!(runs, [("ABC", 0., 20.), ("DE", 0., 40.)]);
    let beside = render(
        "<div style='overflow-wrap:anywhere'><i style='float:left;width:10px;height:20px'></i>ABCDE</div>",
        30.,
    );
    let runs: Vec<_> = beside
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y))
        .collect();
    assert_eq!(runs, [("AB", 10., 0.), ("CDE", 0., 20.)]);
}

#[test]
fn a_padded_child_moves_with_its_first_base_and_following_mark() {
    let scene = render(
        "<div style='overflow-wrap:anywhere'>ABC<a id=t href=x style='padding-left:3px'>e<b>\u{301}</b>XYZ</a></div>",
        30.,
    );
    assert_eq!(scene.anchors["t"], 20.);
    assert_eq!(scene.runs[1].x, 3.);
    assert_eq!(scene.runs[1].y, 20.);
    assert_eq!(scene.runs[2].y, 20.);
    assert_eq!(scene.hit_test(0., 20.), Some(0));
    assert_eq!(scene.hit_test(23., 20.), None);
}

#[test]
fn a_break_spaces_tab_uses_the_shifted_fragment_origin() {
    let scene = render(
        "<div style='overflow-wrap:anywhere;white-space:break-spaces'>ABCDEFGHI\t</div>",
        80.,
    );
    let runs: Vec<_> = scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y, r.width))
        .collect();
    assert_eq!(
        runs,
        [
            ("ABCDEFGH", 0., 0., 80.),
            ("I", 0., 20., 10.),
            (" ", 10., 20., 70.)
        ]
    );
}

#[test]
fn hanging_spaces_do_not_force_an_emergency_break() {
    let scene = render(
        "<div style='overflow-wrap:anywhere;white-space:pre-wrap;text-align:end'>ABCDE   X</div>",
        30.,
    );
    let runs: Vec<_> = scene
        .runs
        .iter()
        .map(|r| (r.text.as_str(), r.x, r.y, r.width))
        .collect();
    assert_eq!(
        runs,
        [
            ("ABC", 0., 0., 30.),
            ("DE   ", 10., 20., 50.),
            ("X", 20., 40., 10.)
        ]
    );
}

#[test]
fn composed_scalars_cannot_escape_whole_run_validation() {
    let painter = Painter::new().unwrap();
    for wrap in ["anywhere", "break-word"] {
        let source = format!(
            "<body style='margin:0;overflow-wrap:{wrap}'>{}<span>e\u{301}</span>",
            "e".repeat(4095)
        );
        let doc = parse([source.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| None);
        let scene = styled::layout(&doc, &styles, 30., &painter.line_measure());
        assert_eq!(scene.runs.len(), 1);
        assert!(!scene.runs[0].width.is_finite());
    }
}
