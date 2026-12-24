use super::Case;

pub const CASES: &[Case] = &[
    Case {
        name: "wrap",
        container: "flex-wrap:wrap",
        size: [100., 20.],
        items: &[
            ("width:40px;height:10px", "A", [0., 0., 40., 10.]),
            ("width:40px;height:10px", "B", [40., 0., 40., 10.]),
            ("width:40px;height:10px", "C", [0., 10., 40., 10.]),
        ],
    },
    Case {
        name: "wrap-gap",
        container: "flex-wrap:wrap;gap:5px 10px",
        size: [100., 25.],
        items: &[
            ("width:40px;height:10px", "A", [0., 0., 40., 10.]),
            ("width:40px;height:10px", "B", [50., 0., 40., 10.]),
            ("width:40px;height:10px", "C", [0., 15., 40., 10.]),
        ],
    },
    Case {
        name: "wrap-exact",
        container: "flex-wrap:wrap",
        size: [100., 20.],
        items: &[
            ("width:50px", "A", [0., 0., 50., 10.]),
            ("width:50px", "B", [50., 0., 50., 10.]),
            ("width:50px", "C", [0., 10., 50., 10.]),
        ],
    },
    Case {
        name: "wrap-grow",
        container: "flex-wrap:wrap",
        size: [100., 20.],
        items: &[
            ("flex:1 0 40px", "A", [0., 0., 50., 10.]),
            ("flex:1 0 40px", "B", [50., 0., 50., 10.]),
            ("flex:1 0 40px", "C", [0., 10., 100., 10.]),
        ],
    },
    Case {
        name: "wrap-oversize",
        container: "flex-wrap:wrap",
        size: [100., 30.],
        items: &[
            ("width:40px;height:10px", "A", [0., 0., 40., 10.]),
            ("width:120px", "B", [0., 10., 100., 10.]),
            ("width:40px;height:10px", "C", [0., 20., 40., 10.]),
        ],
    },
    Case {
        name: "wrap-justify",
        container: "flex-wrap:wrap;justify-content:center",
        size: [100., 20.],
        items: &[
            ("width:40px;height:10px", "A", [10., 0., 40., 10.]),
            ("width:40px;height:10px", "B", [50., 0., 40., 10.]),
            ("width:40px;height:10px", "C", [30., 10., 40., 10.]),
        ],
    },
    Case {
        name: "wrap-margin",
        container: "flex-wrap:wrap",
        size: [100., 20.],
        items: &[
            ("width:40px;height:10px", "A", [0., 0., 40., 10.]),
            ("width:40px;height:10px", "B", [40., 0., 40., 10.]),
            (
                "width:40px;height:10px;margin-left:auto",
                "C",
                [60., 10., 40., 10.],
            ),
        ],
    },
    Case {
        name: "lines-stretch",
        container: "flex-wrap:wrap;height:60px",
        size: [100., 60.],
        items: &[
            ("", "ABCDEF", [0., 0., 60., 30.]),
            ("", "GHIJKL", [0., 30., 60., 30.]),
        ],
    },
    Case {
        name: "lines-one",
        container: "flex-wrap:wrap;height:40px",
        size: [100., 40.],
        items: &[("", "A", [0., 0., 10., 40.])],
    },
    Case {
        name: "lines-center",
        container: "flex-wrap:wrap;height:60px;align-content:center",
        size: [100., 60.],
        items: &[
            ("", "ABCDEF", [0., 20., 60., 10.]),
            ("", "GHIJKL", [0., 30., 60., 10.]),
        ],
    },
    Case {
        name: "lines-between",
        container: "flex-wrap:wrap;height:60px;align-content:space-between",
        size: [100., 60.],
        items: &[
            ("", "ABCDEF", [0., 0., 60., 10.]),
            ("", "GHIJKL", [0., 50., 60., 10.]),
        ],
    },
    Case {
        name: "lines-overflow",
        container: "flex-wrap:wrap;height:10px;align-content:end",
        size: [100., 10.],
        items: &[
            ("", "ABCDEF", [0., -10., 60., 10.]),
            ("", "GHIJKL", [0., 0., 60., 10.]),
        ],
    },
    Case {
        name: "reverse-lines",
        container: "flex-wrap:wrap-reverse",
        size: [100., 20.],
        items: &[
            ("width:40px;height:10px", "A", [0., 10., 40., 10.]),
            ("width:40px;height:10px", "B", [40., 10., 40., 10.]),
            ("width:40px;height:10px", "C", [0., 0., 40., 10.]),
        ],
    },
    Case {
        name: "reverse-end",
        container: "flex-wrap:wrap-reverse;align-items:flex-end",
        size: [100., 30.],
        items: &[
            ("width:40px;height:10px", "A", [0., 0., 40., 10.]),
            ("width:40px;height:30px", "B", [40., 0., 40., 30.]),
        ],
    },
    Case {
        name: "reverse-edge",
        container: "flex-wrap:wrap-reverse",
        size: [100., 30.],
        items: &[
            ("width:40px;height:10px", "A", [0., 20., 40., 10.]),
            ("width:40px;height:30px", "B", [40., 0., 40., 30.]),
        ],
    },
    Case {
        name: "lines-baseline",
        container: "flex-wrap:wrap;align-items:baseline",
        size: [100., 40.],
        items: &[
            ("width:40px", "A", [0., 10., 40., 10.]),
            ("width:40px;line-height:30px", "B", [40., 0., 40., 30.]),
            ("width:40px", "C", [0., 30., 40., 10.]),
        ],
    },
    Case {
        name: "flow-reverse",
        container: "flex-flow:row-reverse wrap",
        size: [100., 20.],
        items: &[
            ("width:40px;height:10px", "A", [60., 0., 40., 10.]),
            ("width:40px;height:10px", "B", [20., 0., 40., 10.]),
            ("width:40px;height:10px", "C", [60., 10., 40., 10.]),
        ],
    },
];
