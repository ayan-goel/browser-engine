//! Track sizing functions on one axis, from fixed lengths to shared contributions.
use super::Case;

pub(super) const CASES: &[Case] = &[
    Case {
        name: "fixed-lengths",
        container: "grid-template-columns:20px 30px",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("", "B", [20., 0., 30., 10.]),
        ],
    },
    Case {
        name: "percentages",
        container: "grid-template-columns:25% 50%",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 25., 10.]),
            ("", "B", [25., 0., 50., 10.]),
        ],
    },
    Case {
        name: "calculated",
        container: "grid-template-columns:calc(1em + 4px) calc(50% - 10px)",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("", "B", [20., 0., 40., 10.]),
        ],
    },
    Case {
        name: "weighted-fractions",
        container: "grid-template-columns:1fr 3fr",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 25., 10.]),
            ("", "B", [25., 0., 75., 10.]),
        ],
    },
    Case {
        name: "fractions-after-gaps",
        container: "grid-template-columns:20px 1fr 1fr;column-gap:10px",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("", "B", [30., 0., 30., 10.]),
            ("", "C", [70., 0., 30., 10.]),
        ],
    },
    Case {
        name: "partial-fractions",
        container: "grid-template-columns:.2fr .3fr",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("", "B", [20., 0., 30., 10.]),
        ],
    },
    Case {
        name: "zero-fraction",
        container: "grid-template-columns:0fr 1fr",
        size: [100., 10.],
        items: &[
            ("", "AA", [0., 0., 20., 10.]),
            ("", "B", [20., 0., 80., 10.]),
        ],
    },
    Case {
        name: "fraction-content-floor",
        container: "grid-template-columns:1fr 1fr",
        size: [100., 10.],
        items: &[
            ("", "AAAAAAA", [0., 0., 70., 10.]),
            ("", "B", [70., 0., 30., 10.]),
        ],
    },
    Case {
        name: "fraction-without-floor",
        container: "grid-template-columns:repeat(2,minmax(0,1fr))",
        size: [100., 10.],
        items: &[
            ("", "AAAAAAA", [0., 0., 50., 10.]),
            ("", "B", [50., 0., 50., 10.]),
        ],
    },
    Case {
        name: "fraction-item-minimum",
        container: "grid-template-columns:1fr 1fr",
        size: [100., 10.],
        items: &[
            ("min-width:0", "AAAAAAA", [0., 0., 50., 10.]),
            ("", "B", [50., 0., 50., 10.]),
        ],
    },
    Case {
        name: "fraction-pixel-minimum",
        container: "grid-template-columns:minmax(70px,1fr) 1fr",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 70., 10.]),
            ("", "B", [70., 0., 30., 10.]),
        ],
    },
    Case {
        name: "auto-stretches",
        container: "grid-template-columns:auto auto",
        size: [100., 10.],
        items: &[
            ("", "AA", [0., 0., 55., 10.]),
            ("", "B", [55., 0., 45., 10.]),
        ],
    },
    Case {
        name: "auto-fits-when-started",
        container: "grid-template-columns:auto auto;justify-content:start",
        size: [100., 10.],
        items: &[
            ("", "AA", [0., 0., 20., 10.]),
            ("", "B", [20., 0., 10., 10.]),
        ],
    },
    Case {
        name: "auto-between-bounds",
        container: "grid-template-columns:auto auto",
        size: [70., 20.],
        items: &[
            ("", "AAA BB", [0., 0., 40., 20.]),
            ("", "CC DD", [40., 0., 30., 20.]),
        ],
    },
    Case {
        name: "min-content",
        container: "grid-template-columns:min-content 1fr",
        size: [100., 20.],
        items: &[
            ("", "AA BBB", [0., 0., 30., 20.]),
            ("", "C", [30., 0., 70., 20.]),
        ],
    },
    Case {
        name: "max-content",
        container: "grid-template-columns:max-content 1fr",
        size: [100., 10.],
        items: &[
            ("", "AA BBB", [0., 0., 60., 10.]),
            ("", "C", [60., 0., 40., 10.]),
        ],
    },
    Case {
        name: "content-tracks-never-stretch",
        container: "grid-template-columns:max-content max-content",
        size: [100., 10.],
        items: &[
            ("", "AA", [0., 0., 20., 10.]),
            ("", "B", [20., 0., 10., 10.]),
        ],
    },
    Case {
        name: "bounded-growth",
        container: "grid-template-columns:minmax(10px,30px) minmax(20px,90px)",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 30., 10.]),
            ("", "B", [30., 0., 70., 10.]),
        ],
    },
    Case {
        name: "minimum-wins",
        container: "grid-template-columns:minmax(40px,10px) 1fr",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 40., 10.]),
            ("", "B", [40., 0., 60., 10.]),
        ],
    },
    Case {
        name: "fixed-maximum-caps-content",
        container: "grid-template-columns:minmax(auto,20px) 30px",
        size: [100., 10.],
        items: &[
            ("", "AAAA", [0., 0., 20., 10.]),
            ("", "B", [20., 0., 30., 10.]),
        ],
    },
    Case {
        name: "min-content-minimum",
        container: "grid-template-columns:minmax(min-content,20px) 30px",
        size: [100., 10.],
        items: &[
            ("", "AAAA", [0., 0., 40., 10.]),
            ("", "B", [40., 0., 30., 10.]),
        ],
    },
];
