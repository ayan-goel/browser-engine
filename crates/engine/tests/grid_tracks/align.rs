//! Alignment of tracks inside the container and items inside their areas.
use super::Case;

pub(super) const CASES: &[Case] = &[
    Case {
        name: "justify-items",
        container: "grid-template-columns:30px 30px;justify-items:center",
        size: [100., 10.],
        items: &[
            ("", "A", [10., 0., 10., 10.]),
            ("", "B", [40., 0., 10., 10.]),
        ],
    },
    Case {
        name: "justify-self",
        container: "grid-template-columns:30px 30px",
        size: [100., 10.],
        items: &[
            ("justify-self:end", "A", [20., 0., 10., 10.]),
            ("justify-self:left", "B", [30., 0., 10., 10.]),
        ],
    },
    Case {
        name: "justify-self-over-items",
        container: "grid-template-columns:30px 30px;justify-items:end",
        size: [100., 10.],
        items: &[
            ("justify-self:stretch", "A", [0., 0., 30., 10.]),
            ("justify-self:auto", "B", [50., 0., 10., 10.]),
        ],
    },
    Case {
        name: "justify-overflow",
        container: "grid-template-columns:30px 30px;justify-items:center",
        size: [100., 10.],
        items: &[
            ("", "AAAAA", [-10., 0., 50., 10.]),
            ("", "B", [40., 0., 10., 10.]),
        ],
    },
    Case {
        name: "align-items",
        container: "grid-template-columns:30px 30px;align-items:center",
        size: [100., 30.],
        items: &[
            ("", "A", [0., 10., 30., 10.]),
            ("height:30px", "B", [30., 0., 30., 30.]),
        ],
    },
    Case {
        name: "align-self",
        container: "grid-template-columns:30px 30px;align-items:end",
        size: [100., 30.],
        items: &[
            ("align-self:start", "A", [0., 0., 30., 10.]),
            ("height:30px", "B", [30., 0., 30., 30.]),
        ],
    },
    Case {
        name: "align-self-end",
        container: "grid-template-columns:30px 30px",
        size: [100., 30.],
        items: &[
            ("align-self:end", "A", [0., 20., 30., 10.]),
            ("height:30px", "B", [30., 0., 30., 30.]),
        ],
    },
    Case {
        name: "declared-height",
        container: "grid-template-columns:30px 30px;grid-auto-rows:30px",
        size: [100., 30.],
        items: &[
            ("height:10px", "A", [0., 0., 30., 10.]),
            ("max-height:20px", "B", [30., 0., 30., 20.]),
        ],
    },
    Case {
        name: "tracks-between",
        container: "grid-template-columns:repeat(3,20px);justify-content:space-between",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("", "B", [40., 0., 20., 10.]),
            ("", "C", [80., 0., 20., 10.]),
        ],
    },
    Case {
        name: "tracks-evenly",
        container: "grid-template-columns:20px 20px;justify-content:space-evenly",
        size: [100., 10.],
        items: &[
            ("", "A", [20., 0., 20., 10.]),
            ("", "B", [60., 0., 20., 10.]),
        ],
    },
    Case {
        name: "tracks-around",
        container: "grid-template-columns:20px 20px;justify-content:space-around",
        size: [100., 10.],
        items: &[
            ("", "A", [15., 0., 20., 10.]),
            ("", "B", [65., 0., 20., 10.]),
        ],
    },
    Case {
        name: "tracks-end-overflow",
        container: "grid-template-columns:60px 60px;justify-content:end",
        size: [100., 10.],
        items: &[
            ("", "A", [-20., 0., 60., 10.]),
            ("", "B", [40., 0., 60., 10.]),
        ],
    },
    Case {
        name: "span-over-distributed-tracks",
        container: "grid-template-columns:repeat(3,20px);justify-content:space-between",
        size: [100., 10.],
        items: &[
            ("grid-column:span 2", "A", [0., 0., 60., 10.]),
            ("", "B", [80., 0., 20., 10.]),
        ],
    },
    Case {
        name: "rows-center",
        container: "align-content:center;height:50px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 15., 100., 10.]),
            ("", "B", [0., 25., 100., 10.]),
        ],
    },
    Case {
        name: "rows-between",
        container: "align-content:space-between;height:50px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("", "B", [0., 40., 100., 10.]),
        ],
    },
    Case {
        name: "rows-end-with-gap",
        container: "align-content:end;height:50px;row-gap:5px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 25., 100., 10.]),
            ("", "B", [0., 40., 100., 10.]),
        ],
    },
    Case {
        name: "baseline",
        container: "grid-template-columns:30px 30px;align-items:baseline",
        size: [100., 20.],
        items: &[
            ("line-height:20px", "A", [0., 0., 30., 20.]),
            ("", "B", [30., 5., 30., 10.]),
        ],
    },
    Case {
        name: "baseline-grows-row",
        container: "grid-template-columns:30px 30px;align-items:baseline",
        size: [100., 40.],
        items: &[
            ("margin-top:10px", "A", [0., 10., 30., 10.]),
            ("padding-bottom:20px", "B", [30., 10., 30., 30.]),
        ],
    },
    Case {
        name: "auto-margins",
        container: "grid-template-columns:30px 30px",
        size: [100., 30.],
        items: &[
            ("margin:auto", "A", [10., 10., 10., 10.]),
            ("height:30px;margin-left:auto", "B", [50., 0., 10., 30.]),
        ],
    },
    Case {
        name: "implicit-column",
        container: "justify-items:end",
        size: [100., 20.],
        items: &[
            ("", "A", [90., 0., 10., 10.]),
            ("", "BB", [80., 10., 20., 10.]),
        ],
    },
    Case {
        name: "implicit-item",
        container: "",
        size: [100., 20.],
        items: &[
            ("justify-self:center", "A", [45., 0., 10., 10.]),
            ("", "B", [0., 10., 100., 10.]),
        ],
    },
    Case {
        name: "percentage-gaps",
        container: "grid-template-columns:20px 20px;gap:10%;height:50px;align-content:start",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("", "B", [30., 0., 20., 10.]),
            ("", "C", [0., 15., 20., 10.]),
        ],
    },
    Case {
        name: "normal-stretch-combined",
        container: "grid-template-columns:auto auto;gap:10px;height:50px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 45., 20.]),
            ("", "B", [55., 0., 45., 20.]),
            ("", "C", [0., 30., 45., 20.]),
        ],
    },
];
