use super::*;

fn rows(mode: &str, text: &str, width: f64) -> Scene {
    render(
        &format!("<body style='margin:0;line-height:20px;white-space:{mode}'>{text}"),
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
fn only_break_after_spaces_and_count_each_trailing_advance() {
    for mode in ["break-spaces", "wrap break-spaces", "break-spaces wrap"] {
        for end in ["", "\r\n", "<br>"] {
            let text = format!("AB    C    {end}");
            let exact = rows(mode, &text, 40.);
            assert_eq!(
                positions(&exact),
                [("AB  ", 0., 0.), ("  C ", 0., 20.), ("   ", 0., 40.)]
            );
            let narrow = rows(mode, &text, 39.);
            assert_eq!(
                positions(&narrow),
                [
                    ("AB ", 0., 0.),
                    ("   ", 0., 20.),
                    ("C  ", 0., 40.),
                    ("  ", 0., 60.)
                ]
            );
            assert_eq!(narrow.height, 80.);
        }
        let overflow = rows(mode, "long  A", 10.);
        assert_eq!(
            positions(&overflow),
            [("long ", 0., 0.), (" ", 0., 20.), ("A", 0., 40.)]
        );
    }
}

#[test]
fn closing_padding_and_owned_spaces_fit_before_the_next_inline() {
    let scene = rows(
        "break-spaces",
        "<a href=x id=l style='padding:0 2px;background:blue'>A  </a><b> B</b>",
        32.,
    );
    assert_eq!(
        positions(&scene),
        [("A ", 2., 0.), (" ", 0., 20.), (" B", 12., 20.)]
    );
    assert_eq!(scene.anchors["l"], 0.);
    for (y, edge) in [(10., 22.), (30., 12.)] {
        assert_eq!(scene.hit_test(edge - 1., y), Some(0));
        assert_eq!(scene.hit_test(edge, y), None);
    }
    let child = rows(
        "break-spaces",
        "A <span style='white-space:pre'> B</span>",
        20.,
    );
    assert_eq!(positions(&child), [("A ", 0., 0.), (" B", 0., 20.)]);
}

#[test]
fn tabs_fit_at_block_stops_and_reposition_after_breaks() {
    let scene = rows("break-spaces", "<a href=x>A \t\tB\r\n\n\tC\r</a>", 80.);
    assert_eq!(
        positions(&scene),
        [
            ("A ", 0., 0.),
            (" ", 20., 0.),
            (" ", 0., 20.),
            ("B", 0., 40.),
            (" ", 0., 80.),
            ("C", 0., 100.)
        ]
    );
    assert_eq!(scene.height, 120.);
    for (i, width) in [(1, 60.), (2, 80.), (4, 80.)] {
        let run = &scene.runs[i];
        assert_eq!(run.width, width);
        assert_eq!(scene.hit_test(79., run.y + 5.), Some(0));
        assert_eq!(scene.hit_test(80., run.y + 5.), None);
    }
    let narrow = rows("break-spaces", "A B\tC", 79.);
    assert_eq!(
        positions(&narrow),
        [
            ("A ", 0., 0.),
            ("B", 0., 20.),
            (" ", 10., 20.),
            ("C", 0., 40.)
        ]
    );
    assert_eq!(narrow.runs[2].width, 70.);
}

#[test]
fn collapsed_nowrap_preserves_only_forced_breaks_and_trims_across_edges() {
    for mode in ["preserve-breaks nowrap", "nowrap preserve-breaks"] {
        let scene = rows(
            mode,
            " \t<a href=x>AB \t CD \t\r\n\n \tEF GH</a><br> I\r",
            20.,
        );
        assert_eq!(
            positions(&scene),
            [("AB CD", 0., 0.), ("EF GH", 0., 40.), ("I", 0., 60.)]
        );
        assert_eq!(scene.height, 80.);
        assert_eq!(scene.hit_test(49., 10.), Some(0));
        assert_eq!(scene.hit_test(50., 10.), None);
        let content = "A<a href=x style='padding:0 2px'> \t</a> \n B";
        let control = "A<a href=x style='padding:0 2px'></a><br>B";
        assert_eq!(rows(mode, content, 10.), rows("nowrap", control, 10.));
        let mixed = rows(
            mode,
            "A \t<b style='white-space:discard-before discard-after'>B</b> \n C",
            20.,
        );
        assert_eq!(
            positions(&mixed),
            [("A", 0., 0.), ("B", 10., 0.), ("C", 0., 20.)]
        );
    }
}

#[test]
fn a_long_sequence_does_not_measure_every_prefix() {
    use std::cell::Cell;
    let spaces = " ".repeat(10_000);
    let page = format!("<body style='margin:0;white-space:break-spaces'>{spaces}");
    let doc = parse([page.as_bytes()], None).unwrap();
    let styles = crate::css::compute(&doc, &|_| None);
    let measured = Cell::new(0);
    let scene = layout(&doc, &styles, 5000., &|text, _| {
        measured.set(measured.get() + text.len());
        text.len() as f64 * 10.
    });
    assert_eq!(scene.runs.len(), 20);
    assert!(scene.runs.iter().all(|run| run.text.len() == 500));
    // Count measured bytes to catch quadratic scans independently of CPU load.
    assert!(measured.get() < 10 * spaces.len());
}

#[test]
fn a_pre_wrap_child_cannot_hang_the_preceding_break_spaces_run() {
    let overflow = rows(
        "break-spaces",
        "AB <span style='white-space:pre-wrap'> </span>",
        20.,
    );
    assert_eq!(positions(&overflow), [("AB ", 0., 0.), (" ", 0., 20.)]);
    let padded = rows(
        "break-spaces",
        "A <span style='white-space:pre-wrap;padding-left:1px'> </span>",
        20.,
    );
    assert_eq!(positions(&padded), [("A ", 0., 0.), (" ", 1., 20.)]);
}
