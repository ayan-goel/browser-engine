//! Row sizes under automatic, limited and definite heights.
use super::Case;

pub(super) const CASES: &[Case] = &[
    Case {
        name: "row-fixed",
        container: "grid-template-rows:20px 30px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 100., 20.]),
            ("", "B", [0., 20., 100., 30.]),
        ],
    },
    Case {
        name: "row-fractions",
        container: "grid-template-rows:1fr 2fr;height:60px",
        size: [100., 60.],
        items: &[
            ("", "A", [0., 0., 100., 20.]),
            ("", "B", [0., 20., 100., 40.]),
        ],
    },
    Case {
        name: "row-fractions-from-content",
        container: "grid-template-rows:1fr 2fr",
        size: [100., 60.],
        items: &[
            ("", "A", [0., 0., 100., 20.]),
            ("height:40px", "B", [0., 20., 100., 40.]),
        ],
    },
    Case {
        name: "row-fractions-fill-minimum",
        container: "grid-template-rows:1fr 2fr;min-height:60px",
        size: [100., 60.],
        items: &[
            ("", "A", [0., 0., 100., 20.]),
            ("", "B", [0., 20., 100., 40.]),
        ],
    },
    Case {
        name: "row-fraction-stops-at-maximum",
        container: "grid-template-rows:minmax(0,1fr) 10px;max-height:30px",
        size: [100., 30.],
        items: &[
            ("height:40px", "A", [0., 0., 100., 40.]),
            ("", "B", [0., 20., 100., 10.]),
        ],
    },
    Case {
        name: "row-percentages",
        container: "grid-template-rows:25% 1fr;height:80px",
        size: [100., 80.],
        items: &[
            ("", "A", [0., 0., 100., 20.]),
            ("", "B", [0., 20., 100., 60.]),
        ],
    },
    Case {
        name: "row-cyclic-percentage",
        container: "grid-template-rows:50% auto",
        size: [100., 40.],
        items: &[
            ("height:30px", "A", [0., 0., 100., 30.]),
            ("", "B", [0., 20., 100., 20.]),
        ],
    },
    Case {
        name: "row-implicit-pattern",
        container: "grid-auto-rows:10px 20px",
        size: [100., 40.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("", "B", [0., 10., 100., 20.]),
            ("", "C", [0., 30., 100., 10.]),
        ],
    },
    Case {
        name: "row-auto-fills-minimum",
        container: "grid-template-rows:auto 10px;min-height:60px",
        size: [100., 60.],
        items: &[
            ("", "A", [0., 0., 100., 50.]),
            ("", "B", [0., 50., 100., 10.]),
        ],
    },
    Case {
        name: "row-span-grows-rows",
        container: "grid-template-columns:20px 20px",
        size: [100., 40.],
        items: &[
            ("grid-row:span 2;height:40px", "A", [0., 0., 20., 40.]),
            ("", "B", [20., 0., 20., 20.]),
            ("", "C", [20., 20., 20., 20.]),
        ],
    },
    Case {
        name: "row-minimum-row",
        container: "grid-template-rows:minmax(20px,auto) minmax(5px,auto)",
        size: [100., 30.],
        items: &[
            ("", "A", [0., 0., 100., 20.]),
            ("", "B", [0., 20., 100., 10.]),
        ],
    },
    Case {
        name: "row-header-body-footer",
        container: "grid-template-rows:auto minmax(0,1fr) auto;height:60px",
        size: [100., 60.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("", "B", [0., 10., 100., 40.]),
            ("", "C", [0., 50., 100., 10.]),
        ],
    },
    Case {
        name: "row-percentage-of-final-row",
        container: "grid-template-rows:auto minmax(0,1fr);height:50px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("height:50%", "B", [0., 10., 100., 20.]),
        ],
    },
    Case {
        name: "row-item-minimum-zero",
        container: "grid-template-rows:auto;height:20px",
        size: [100., 20.],
        items: &[("min-height:0", "A B C D E F", [0., 0., 100., 20.])],
    },
    Case {
        name: "row-gaps",
        container: "grid-template-columns:20px 20px;gap:5px",
        size: [100., 25.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("", "B", [25., 0., 20., 10.]),
            ("", "C", [0., 15., 20., 10.]),
        ],
    },
];
