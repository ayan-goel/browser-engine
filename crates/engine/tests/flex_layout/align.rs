use super::Case;

const fn case(
    name: &'static str,
    container: &'static str,
    height: f64,
    items: &'static [(&'static str, &'static str, super::Rect)],
) -> Case {
    Case {
        name,
        container,
        size: [100., height],
        items,
    }
}

const BOX: &str = "width:20px;height:10px";
const TALL: &str = "width:20px;height:30px";
const WIDE: &str = "ABCDEFGH";

pub const CASES: &[Case] = &[
    case(
        "gap",
        "gap:5px",
        10.,
        &[
            (BOX, "", [0., 0., 20., 10.]),
            (BOX, "", [25., 0., 20., 10.]),
            (BOX, "", [50., 0., 20., 10.]),
        ],
    ),
    case(
        "gap-percent",
        "column-gap:10%",
        10.,
        &[
            (BOX, "", [0., 0., 20., 10.]),
            (BOX, "", [30., 0., 20., 10.]),
        ],
    ),
    case(
        "cross-gap",
        "row-gap:9px",
        10.,
        &[
            (BOX, "", [0., 0., 20., 10.]),
            (BOX, "", [20., 0., 20., 10.]),
        ],
    ),
    case(
        "gap-shrink",
        "gap:20px",
        10.,
        &[
            ("width:60px", "A", [0., 0., 40., 10.]),
            ("width:60px", "B", [60., 0., 40., 10.]),
        ],
    ),
    case(
        "end",
        "justify-content:end",
        10.,
        &[
            (BOX, "", [60., 0., 20., 10.]),
            (BOX, "", [80., 0., 20., 10.]),
        ],
    ),
    case(
        "center-gap",
        "justify-content:center;gap:10px",
        10.,
        &[
            (BOX, "", [25., 0., 20., 10.]),
            (BOX, "", [55., 0., 20., 10.]),
        ],
    ),
    case(
        "between",
        "justify-content:space-between;gap:5px",
        10.,
        &[
            (BOX, "", [0., 0., 20., 10.]),
            (BOX, "", [40., 0., 20., 10.]),
            (BOX, "", [80., 0., 20., 10.]),
        ],
    ),
    case(
        "between-one",
        "justify-content:space-between",
        10.,
        &[(BOX, "", [0., 0., 20., 10.])],
    ),
    case(
        "around",
        "justify-content:space-around",
        10.,
        &[
            (BOX, "", [15., 0., 20., 10.]),
            (BOX, "", [65., 0., 20., 10.]),
        ],
    ),
    case(
        "evenly",
        "justify-content:space-evenly",
        10.,
        &[
            (BOX, "", [20., 0., 20., 10.]),
            (BOX, "", [60., 0., 20., 10.]),
        ],
    ),
    case(
        "center-overflow",
        "justify-content:center",
        10.,
        &[
            ("", WIDE, [-30., 0., 80., 10.]),
            ("", WIDE, [50., 0., 80., 10.]),
        ],
    ),
    case(
        "between-overflow",
        "justify-content:space-between",
        10.,
        &[
            ("", WIDE, [0., 0., 80., 10.]),
            ("", WIDE, [80., 0., 80., 10.]),
        ],
    ),
    case(
        "auto-main",
        "justify-content:center",
        10.,
        &[
            (BOX, "", [0., 0., 20., 10.]),
            (
                "width:20px;height:10px;margin-left:auto",
                "",
                [80., 0., 20., 10.],
            ),
        ],
    ),
    case(
        "cross-center",
        "align-items:center;height:50px",
        50.,
        &[
            (BOX, "AB", [0., 20., 20., 10.]),
            (TALL, "C", [20., 10., 20., 30.]),
        ],
    ),
    case(
        "cross-end",
        "align-items:end",
        30.,
        &[
            (BOX, "AB", [0., 20., 20., 10.]),
            (TALL, "C", [20., 0., 20., 30.]),
        ],
    ),
    case(
        "self",
        "align-items:center;height:40px",
        40.,
        &[
            ("align-self:start", "A", [0., 0., 10., 10.]),
            ("align-self:stretch", "B", [10., 0., 10., 40.]),
            ("align-self:flex-end", "C", [20., 30., 10., 10.]),
            ("", "D", [30., 15., 10., 10.]),
        ],
    ),
    case(
        "baseline",
        "align-items:baseline",
        30.,
        &[
            ("", "A", [0., 10., 10., 10.]),
            ("line-height:30px", "B", [10., 0., 10., 30.]),
        ],
    ),
    case(
        "auto-cross",
        "align-items:end;height:50px",
        50.,
        &[(
            "width:20px;height:10px;margin:auto",
            "A",
            [40., 20., 20., 10.],
        )],
    ),
    case(
        "grid-rows",
        "display:grid;gap:6px 40px",
        42.,
        &[
            ("", "A", [0., 0., 100., 10.]),
            ("", "B", [0., 16., 100., 10.]),
            ("", "C", [0., 32., 100., 10.]),
        ],
    ),
    case(
        "grid-definite",
        "display:grid;row-gap:10%;height:50px",
        50.,
        &[
            (BOX, "A", [0., 0., 20., 10.]),
            (BOX, "B", [0., 27.5, 20., 10.]),
        ],
    ),
];
