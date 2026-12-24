//! Contributions from spanning items and from the boxes of single ones.
use super::Case;

pub(super) const CASES: &[Case] = &[
    Case {
        name: "span-over-fixed-and-auto",
        container: "grid-template-columns:20px auto auto;justify-content:start",
        size: [100., 10.],
        items: &[
            ("grid-column:span 2", "AAAAAA", [0., 0., 60., 10.]),
            ("", "B", [60., 0., 10., 10.]),
        ],
    },
    Case {
        name: "span-shares-equally",
        container: "grid-template-columns:auto auto auto;justify-content:start",
        size: [100., 10.],
        items: &[
            ("grid-column:span 2", "AAAAAA", [0., 0., 60., 10.]),
            ("", "B", [60., 0., 10., 10.]),
        ],
    },
    Case {
        name: "span-after-single-items",
        container: "grid-template-columns:auto auto;justify-content:start",
        size: [100., 20.],
        items: &[
            ("", "AA", [0., 0., 30., 10.]),
            ("", "B", [30., 0., 20., 10.]),
            ("grid-column:span 2", "CCCCC", [0., 10., 50., 10.]),
        ],
    },
    Case {
        name: "span-respects-limits",
        container: "grid-template-columns:minmax(auto,10px) auto;justify-content:start",
        size: [100., 20.],
        items: &[
            ("grid-column:span 2", "AAAA", [0., 0., 40., 10.]),
            ("", "B", [0., 10., 10., 10.]),
            ("", "C", [10., 10., 30., 10.]),
        ],
    },
    Case {
        name: "span-includes-gaps",
        container: "grid-template-columns:auto auto;justify-content:start;column-gap:10px",
        size: [100., 20.],
        items: &[
            ("grid-column:span 2", "AAAAA", [0., 0., 50., 10.]),
            ("", "B", [0., 10., 20., 10.]),
            ("", "C", [30., 10., 20., 10.]),
        ],
    },
    Case {
        name: "span-over-fractions",
        container: "grid-template-columns:1fr 1fr",
        size: [60., 20.],
        items: &[
            ("grid-column:span 2", "AAAAAAAA", [0., 0., 60., 10.]),
            ("", "B", [0., 10., 30., 10.]),
            ("", "C", [30., 10., 30., 10.]),
        ],
    },
    Case {
        name: "item-minimum-zero",
        container: "grid-template-columns:auto 50px",
        size: [60., 10.],
        items: &[
            ("min-width:0", "AAAA", [0., 0., 10., 10.]),
            ("", "B", [10., 0., 50., 10.]),
        ],
    },
    Case {
        name: "item-pixel-width",
        container: "grid-template-columns:auto 1fr",
        size: [100., 10.],
        items: &[
            ("width:30px", "A", [0., 0., 30., 10.]),
            ("", "B", [30., 0., 70., 10.]),
        ],
    },
    Case {
        name: "item-edges",
        container: "grid-template-columns:auto 1fr",
        size: [100., 20.],
        items: &[
            ("margin:5px;padding:0 5px", "A", [5., 5., 20., 10.]),
            ("", "B", [30., 0., 70., 20.]),
        ],
    },
    Case {
        name: "item-percentage-width",
        container: "grid-template-columns:50px 50px",
        size: [100., 10.],
        items: &[
            ("width:50%", "A", [0., 0., 25., 10.]),
            ("", "B", [50., 0., 50., 10.]),
        ],
    },
    Case {
        name: "item-maximum",
        container: "grid-template-columns:60px 20px",
        size: [100., 10.],
        items: &[
            ("max-width:40px", "A", [0., 0., 40., 10.]),
            ("", "B", [60., 0., 20., 10.]),
        ],
    },
    Case {
        name: "implicit-pattern",
        container: "grid-template-columns:20px;grid-auto-columns:30px 10px",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("grid-column:2", "B", [20., 0., 30., 10.]),
            ("grid-column:3", "C", [50., 0., 10., 10.]),
            ("grid-column:4", "D", [60., 0., 30., 10.]),
        ],
    },
    Case {
        name: "rejected-list-keeps-earlier",
        container: "grid-template-columns:40px;grid-template-columns:[a] 10px",
        size: [100., 20.],
        items: &[
            ("", "A", [0., 0., 40., 10.]),
            ("", "B", [0., 10., 40., 10.]),
        ],
    },
];
