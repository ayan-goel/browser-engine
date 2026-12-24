//! Line numbers, spans and sparse automatic placement.
use super::Case;

pub(super) const CASES: &[Case] = &[
    Case {
        name: "line-then-auto",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 20.],
        items: &[
            ("grid-column:3", "A", [40., 0., 20., 10.]),
            ("", "B", [0., 10., 20., 10.]),
        ],
    },
    Case {
        name: "explicit-overlap",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 10.],
        items: &[
            ("grid-column:1/3;grid-row:1", "A", [0., 0., 40., 10.]),
            ("grid-column:2;grid-row:1", "B", [20., 0., 20., 10.]),
        ],
    },
    Case {
        name: "negative-lines",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 20.],
        items: &[
            ("grid-column:1/-1", "A", [0., 0., 60., 10.]),
            ("grid-column:-2", "B", [40., 10., 20., 10.]),
        ],
    },
    Case {
        name: "swapped-lines",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 10.],
        items: &[
            ("grid-column:3/1", "A", [0., 0., 40., 10.]),
            ("", "B", [40., 0., 20., 10.]),
        ],
    },
    Case {
        name: "equal-lines",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 10.],
        items: &[
            ("grid-column:2/2", "A", [20., 0., 20., 10.]),
            ("", "B", [40., 0., 20., 10.]),
        ],
    },
    Case {
        name: "span-to-line",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 10.],
        items: &[("grid-column:span 2/-1", "A", [20., 0., 40., 10.])],
    },
    Case {
        name: "end-only",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 10.],
        items: &[
            ("grid-column-end:3", "A", [20., 0., 20., 10.]),
            ("", "B", [40., 0., 20., 10.]),
        ],
    },
    Case {
        name: "two-spans",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 10.],
        items: &[
            ("grid-column:span 2/span 3", "A", [0., 0., 40., 10.]),
            ("", "B", [40., 0., 20., 10.]),
        ],
    },
    Case {
        name: "tracks-before-the-first-line",
        container: "grid-template-columns:repeat(3,20px);grid-auto-columns:15px 10px",
        size: [100., 10.],
        items: &[
            ("grid-column:-5", "A", [0., 0., 10., 10.]),
            ("", "B", [10., 0., 20., 10.]),
        ],
    },
    Case {
        name: "negative-line-without-tracks",
        container: "grid-auto-columns:20px",
        size: [100., 10.],
        items: &[("grid-column:-1", "A", [0., 0., 20., 10.])],
    },
    Case {
        name: "row-locked-first",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 20.],
        items: &[
            ("grid-row:2", "A", [0., 10., 20., 10.]),
            ("", "B", [20., 0., 20., 10.]),
            ("grid-row:1", "C", [0., 0., 20., 10.]),
        ],
    },
    Case {
        name: "row-locked-in-order",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 10.],
        items: &[
            ("grid-row:1", "A", [20., 0., 20., 10.]),
            ("grid-row:1;grid-column:1", "B", [0., 0., 20., 10.]),
            ("grid-row:1", "C", [40., 0., 20., 10.]),
        ],
    },
    Case {
        name: "row-locked-adds-columns",
        container: "grid-template-columns:20px;grid-auto-columns:10px",
        size: [100., 10.],
        items: &[
            ("grid-row:1", "A", [0., 0., 20., 10.]),
            ("grid-row:1", "B", [20., 0., 10., 10.]),
            ("grid-row:1", "C", [30., 0., 10., 10.]),
        ],
    },
    Case {
        name: "sparse-holes",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 20.],
        items: &[
            ("grid-column:span 2", "A", [0., 0., 40., 10.]),
            ("grid-column:span 2", "B", [0., 10., 40., 10.]),
            ("", "C", [40., 10., 20., 10.]),
        ],
    },
    Case {
        name: "earlier-column-moves-down",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 20.],
        items: &[
            ("grid-column:2", "A", [20., 0., 20., 10.]),
            ("grid-column:1", "B", [0., 10., 20., 10.]),
            ("grid-column:3", "C", [40., 10., 20., 10.]),
        ],
    },
    Case {
        name: "column-flow",
        container: "grid-template-rows:10px 10px;grid-auto-flow:column;grid-auto-columns:20px",
        size: [100., 20.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("", "B", [0., 10., 20., 10.]),
            ("", "C", [20., 0., 20., 10.]),
        ],
    },
    Case {
        name: "column-flow-locked",
        container: "grid-template-rows:10px 10px;grid-auto-flow:column;grid-auto-columns:20px",
        size: [100., 20.],
        items: &[
            ("grid-column:1", "A", [0., 0., 20., 10.]),
            ("grid-row:1", "B", [20., 0., 20., 10.]),
            ("", "C", [20., 10., 20., 10.]),
        ],
    },
    Case {
        name: "span-adds-columns",
        container: "grid-template-columns:20px;grid-auto-columns:10px",
        size: [100., 20.],
        items: &[
            ("grid-column:span 3", "A", [0., 0., 40., 10.]),
            ("", "B", [0., 10., 20., 10.]),
            ("", "C", [20., 10., 10., 10.]),
        ],
    },
    Case {
        name: "row-span-blocks-cells",
        container: "grid-template-columns:repeat(3,20px);grid-auto-rows:20px",
        size: [100., 40.],
        items: &[
            ("grid-row:span 2", "A", [0., 0., 20., 40.]),
            ("", "B", [20., 0., 20., 20.]),
            ("", "C", [40., 0., 20., 20.]),
            ("", "D", [20., 20., 20., 20.]),
        ],
    },
    Case {
        name: "skipped-rows",
        container: "grid-template-columns:repeat(3,20px);grid-auto-rows:10px",
        size: [100., 30.],
        items: &[
            ("grid-row:3", "A", [0., 20., 20., 10.]),
            ("", "B", [0., 0., 20., 10.]),
        ],
    },
];
