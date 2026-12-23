//! Original narrow-directory examples. Count a row only when both widths agree.
use engine::{css, html, layout::Paint, styled};
use std::collections::HashSet;

// Selector, alignment, hue, RGBA8, expected fragments and last fragment x.
type Row = (
    &'static str,
    &'static str,
    &'static str,
    u32,
    &'static str,
    &'static str,
    f64,
);

const ROWS: [Row; 12] = [
    (":first-child", "left", "0", 0xff0000ff, "inbo", "x", 10.),
    (
        ":nth-child(2)",
        "right",
        "60",
        0xffff00ff,
        "draf",
        "ts",
        30.,
    ),
    (
        ":last-child",
        "center",
        "120",
        0x00ff00ff,
        "invo",
        "ice",
        15.,
    ),
    (
        ":nth-child(odd)",
        "end",
        "180",
        0x00ffffff,
        "week",
        "ly",
        30.,
    ),
    (
        ":nth-child(even)",
        "center",
        "240",
        0x0000ffff,
        "issu",
        "es",
        20.,
    ),
    (
        ":nth-child(3n)",
        "right",
        "300",
        0xff00ffff,
        "read",
        "ing",
        20.,
    ),
    (
        ":nth-child(-n+1)",
        "center",
        "360",
        0xff0000ff,
        "note",
        "s",
        25.,
    ),
    (
        ":nth-child(n+2)",
        "start",
        "-60",
        0xff00ffff,
        "arch",
        "ive",
        10.,
    ),
    (
        ":nth-child(2n+1)",
        "right",
        "420",
        0xffff00ff,
        "payr",
        "oll",
        20.,
    ),
    (
        ":nth-child(3n-2)",
        "center",
        ".5turn",
        0x00ffffff,
        "atta",
        "ch",
        20.,
    ),
    (
        ":nth-child(-2n+2)",
        "end",
        "200grad",
        0x00ffffff,
        "team",
        "s",
        40.,
    ),
    (
        ":nth-child(n+3)",
        "left",
        "-120deg",
        0x0000ffff,
        "revi",
        "ew",
        10.,
    ),
];

fn check(index: usize, row: &Row) -> bool {
    let &(selector, align, hue, color, first_text, last_text, left) = row;
    // Keep two hidden elements in the count. The visible row moves
    // between the first, middle and last positions across examples.
    let before = index % 3;
    let source = format!(
        "<style>body{{margin:0;line-height:20px}}section{{box-sizing:border-box;padding:0 10px}}\
         section[data-kind=folder]{} > a:only-child{{background:hsl({} 100% 50%);overflow-wrap:anywhere}}\
         </style><main>{}<!--gap--><section data-kind=folder style='text-align:{}'>\
         <a href=folder>{}{}</a></section>{}</main>",
        selector,
        hue,
        "<div hidden></div>".repeat(before),
        align,
        first_text,
        last_text,
        "<div hidden></div>".repeat(2 - before)
    );
    let doc = html::parse([source.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let measure = |s: &str, _| s.len() as f64 * 10.;
    let wide = styled::layout(&doc, &styles, 100., &measure);
    let scene = styled::layout(&doc, &styles, 60., &measure);
    let [first, last] = scene.runs.as_slice() else {
        return false;
    };
    let length = 10. * last_text.len() as f64;
    let right = left + length;
    wide.runs.len() == 1
        && wide.height == 20.
        && wide.runs[0].text == format!("{first_text}{last_text}")
        && scene.height == 40.
        && scene.links == ["folder"]
        && first.text == first_text
        && first.x == 10.
        && first.y == 0.
        && first.width == 40.
        && last.text == last_text
        && last.x == left
        && last.width == length
        && last.y == 20.
        && scene
            .items
            .iter()
            .filter(|item| item.paint == Paint::Fill { color })
            .count()
            == 2
        && scene.hit_test(left - 0.5, 20.).is_none()
        && scene.hit_test(left, 20.) == Some(0)
        && scene.hit_test(right - 0.5, 39.5) == Some(0)
        && scene.hit_test(right, 39.5).is_none()
}

#[test]
fn only_the_visible_folder_owns_both_colored_fragments() {
    let mut seen = HashSet::new();
    let mut failed = Vec::new();
    for (i, row) in ROWS.iter().enumerate() {
        assert!(seen.insert(row.0));
        if !check(i, row) {
            failed.push(row.0);
        }
    }
    println!(
        "Local directory selected=12 passed={} failed={} skipped=0",
        12 - failed.len(),
        failed.len()
    );
    assert!(failed.is_empty(), "{failed:?}");
}
