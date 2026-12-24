//! Fixed and automatic repetition, including collapsed empty tracks.
use super::Case;

pub(super) const CASES: &[Case] = &[
    Case {
        name: "count",
        container: "grid-template-columns:repeat(3,20px)",
        size: [100., 20.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("", "B", [20., 0., 20., 10.]),
            ("", "C", [40., 0., 20., 10.]),
            ("", "D", [0., 10., 20., 10.]),
        ],
    },
    Case {
        name: "pattern",
        container: "grid-template-columns:repeat(2,10px 30px)",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 10., 10.]),
            ("", "B", [10., 0., 30., 10.]),
            ("", "C", [40., 0., 10., 10.]),
            ("", "D", [50., 0., 30., 10.]),
        ],
    },
    Case {
        name: "fill",
        container: "grid-template-columns:repeat(auto-fill,30px)",
        size: [100., 20.],
        items: &[
            ("", "A", [0., 0., 30., 10.]),
            ("", "B", [30., 0., 30., 10.]),
            ("", "C", [60., 0., 30., 10.]),
            ("", "D", [0., 10., 30., 10.]),
        ],
    },
    Case {
        name: "fill-exact",
        container: "grid-template-columns:repeat(auto-fill,25%)",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 25., 10.]),
            ("", "B", [25., 0., 25., 10.]),
            ("", "C", [50., 0., 25., 10.]),
            ("", "D", [75., 0., 25., 10.]),
        ],
    },
    Case {
        name: "fill-with-gaps",
        container: "grid-template-columns:repeat(auto-fill,30px);gap:10px",
        size: [100., 30.],
        items: &[
            ("", "A", [0., 0., 30., 10.]),
            ("", "B", [40., 0., 30., 10.]),
            ("", "C", [0., 20., 30., 10.]),
        ],
    },
    Case {
        name: "fill-keeps-empty-tracks",
        container: "grid-template-columns:repeat(auto-fill,minmax(30px,1fr))",
        size: [96., 10.],
        items: &[
            ("", "A", [0., 0., 32., 10.]),
            ("", "B", [32., 0., 32., 10.]),
        ],
    },
    Case {
        name: "fit-collapses-empty-tracks",
        container: "grid-template-columns:repeat(auto-fit,minmax(30px,1fr))",
        size: [96., 10.],
        items: &[
            ("", "A", [0., 0., 48., 10.]),
            ("", "B", [48., 0., 48., 10.]),
        ],
    },
    Case {
        name: "fit-centers-the-rest",
        container: "grid-template-columns:repeat(auto-fit,20px);justify-content:center;gap:10px",
        size: [100., 10.],
        items: &[
            ("", "A", [25., 0., 20., 10.]),
            ("", "B", [55., 0., 20., 10.]),
        ],
    },
    Case {
        name: "fit-drops-inner-gap",
        container: "grid-template-columns:repeat(auto-fit,20px);column-gap:10px",
        size: [100., 10.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("grid-column:3", "B", [30., 0., 20., 10.]),
        ],
    },
    Case {
        name: "fill-beside-fixed",
        container: "grid-template-columns:20px repeat(auto-fill,20px) 10px",
        size: [100., 20.],
        items: &[
            ("", "A", [0., 0., 20., 10.]),
            ("grid-column:4", "B", [60., 0., 20., 10.]),
            ("", "C", [80., 0., 10., 10.]),
            ("", "D", [0., 10., 20., 10.]),
        ],
    },
    Case {
        name: "fill-pattern",
        container: "grid-template-columns:repeat(auto-fill,10px 20px)",
        size: [100., 20.],
        items: &[
            ("grid-column:6", "A", [70., 0., 20., 10.]),
            ("", "B", [0., 10., 10., 10.]),
            ("", "C", [10., 10., 20., 10.]),
        ],
    },
    Case {
        name: "fill-at-least-once",
        container: "grid-template-columns:repeat(auto-fill,120px)",
        size: [100., 20.],
        items: &[
            ("", "A", [0., 0., 120., 10.]),
            ("", "B", [0., 10., 120., 10.]),
        ],
    },
    Case {
        name: "fill-uses-larger-side",
        container: "grid-template-columns:repeat(auto-fill,minmax(20px,40px))",
        size: [100., 20.],
        items: &[
            ("", "A", [0., 0., 40., 10.]),
            ("", "B", [40., 0., 40., 10.]),
            ("", "C", [0., 10., 40., 10.]),
        ],
    },
    Case {
        name: "fill-rows",
        container: "grid-template-rows:repeat(auto-fill,20px);grid-auto-columns:30px;grid-auto-flow:column;height:50px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 30., 20.]),
            ("", "B", [0., 20., 30., 20.]),
            ("", "C", [30., 0., 30., 20.]),
        ],
    },
    Case {
        name: "fill-rows-to-minimum",
        container: "grid-template-rows:repeat(auto-fill,20px);grid-auto-columns:30px;grid-auto-flow:column;min-height:50px",
        size: [100., 60.],
        items: &[
            ("", "A", [0., 0., 30., 20.]),
            ("", "B", [0., 20., 30., 20.]),
            ("", "C", [0., 40., 30., 20.]),
            ("", "D", [30., 0., 30., 20.]),
        ],
    },
];
