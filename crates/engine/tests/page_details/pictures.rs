//! Pictures and boxes on the baseline of a line.
use super::Case;

pub const CASES: &[Case] = &[
    (
        "align baseline",
        "<div>a <img width=20 height=30 style='vertical-align:baseline'> b</div>c",
        &[("a", 0.00, 24.5), ("b", 35.11, 24.5), ("c", 0.00, 44.5)],
    ),
    (
        "align top",
        "<div>a <img width=20 height=30 style='vertical-align:top'> b</div>c",
        &[("a", 0.00, 9.5), ("b", 35.11, 9.5), ("c", 0.00, 39.5)],
    ),
    (
        "align middle",
        "<div>a <img width=20 height=30 style='vertical-align:middle'> b</div>c",
        &[("a", 0.00, 13.2), ("b", 35.11, 13.2), ("c", 0.00, 39.5)],
    ),
    (
        "align bottom",
        "<div>a <img width=20 height=30 style='vertical-align:bottom'> b</div>c",
        &[("a", 0.00, 19.5), ("b", 35.11, 19.5), ("c", 0.00, 39.5)],
    ),
    (
        "align text-top",
        "<div>a <img width=20 height=30 style='vertical-align:text-top'> b</div>c",
        &[("a", 0.00, 9.5), ("b", 35.11, 9.5), ("c", 0.00, 40.5)],
    ),
    (
        "align text-bottom",
        "<div>a <img width=20 height=30 style='vertical-align:text-bottom'> b</div>c",
        &[("a", 0.00, 21.5), ("b", 35.11, 21.5), ("c", 0.00, 41.5)],
    ),
    (
        "align super",
        "<div>a <img width=20 height=30 style='vertical-align:super'> b</div>c",
        &[("a", 0.00, 30.8), ("b", 35.11, 30.8), ("c", 0.00, 50.8)],
    ),
    (
        "align 5px",
        "<div>a <img width=20 height=30 style='vertical-align:5px'> b</div>c",
        &[("a", 0.00, 29.5), ("b", 35.11, 29.5), ("c", 0.00, 49.5)],
    ),
    (
        "one side from the shape",
        "<img width=300 height=100 style='width:90px;height:auto'>a<br>b",
        &[("a", 90.00, 24.5), ("b", 0.00, 44.5)],
    ),
    (
        "limited width keeps the shape",
        "<div style='width:90px'><img width=300 height=100 style='max-width:100%;height:auto'></div>a",
        &[("a", 0.00, 44.5)],
    ),
    (
        "block keeps the shape",
        "<img width=50 height=20 style='display:block;width:100px;height:auto'>a",
        &[("a", 0.00, 49.5)],
    ),
    (
        "spacing attributes",
        "a<img width=10 height=10 hspace=5 vspace=7>b<br>c",
        &[("a", 0.00, 18.5), ("b", 27.11, 18.5), ("c", 0.00, 38.5)],
    ),
    (
        "border attribute",
        "a<img width=10 height=10 border=3>b<br>c",
        &[("a", 0.00, 10.5), ("b", 23.11, 10.5), ("c", 0.00, 30.5)],
    ),
    (
        "inline block align",
        "a<span style='display:inline-block;width:20px;height:50px;vertical-align:middle'></span>b<br>c",
        &[("a", 0.00, 23.2), ("b", 27.11, 23.2), ("c", 0.00, 59.5)],
    ),
];
