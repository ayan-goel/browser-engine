//! Minimum and maximum sizes joined with every flexible step.
use super::Case;

pub const CASES: &[Case] = &[
    Case {
        name: "grow-ceiling",
        container: "",
        size: [100., 10.],
        items: &[
            ("flex:1;max-width:20px", "A", [0., 0., 20., 10.]),
            ("flex:1", "B", [20., 0., 80., 10.]),
        ],
    },
    Case {
        name: "grow-floor",
        container: "",
        size: [100., 10.],
        items: &[
            ("flex:1;min-width:70px", "A", [0., 0., 70., 10.]),
            ("flex:1", "B", [70., 0., 30., 10.]),
        ],
    },
    Case {
        name: "both-sides",
        container: "",
        size: [100., 10.],
        items: &[
            ("flex:1;min-width:60px", "A", [0., 0., 60., 10.]),
            ("flex:1;max-width:10px", "B", [60., 0., 10., 10.]),
            ("flex:1", "C", [70., 0., 30., 10.]),
        ],
    },
    Case {
        name: "shrink-both",
        container: "",
        size: [100., 10.],
        items: &[
            ("width:100px;max-width:30px", "A", [0., 0., 20., 10.]),
            ("width:100px;min-width:80px", "B", [20., 0., 80., 10.]),
        ],
    },
    Case {
        name: "zero-floor",
        container: "",
        size: [100., 10.],
        items: &[
            ("flex:1;min-width:0", "ABCDEF", [0., 0., 50., 10.]),
            ("flex:1", "G", [50., 0., 50., 10.]),
        ],
    },
    Case {
        name: "basis-ceiling",
        container: "",
        size: [100., 10.],
        items: &[
            ("flex:0 0 80px;max-width:50%", "A", [0., 0., 50., 10.]),
            ("flex:1", "B", [50., 0., 50., 10.]),
        ],
    },
    Case {
        name: "border-floor",
        container: "",
        size: [100., 10.],
        items: &[
            (
                "flex:1;min-width:60px;box-sizing:border-box;padding:0 10px",
                "A",
                [0., 0., 60., 10.],
            ),
            ("flex:1", "B", [60., 0., 40., 10.]),
        ],
    },
    Case {
        name: "weighted-floor",
        container: "gap:10px",
        size: [100., 10.],
        items: &[
            ("flex:0 1 60px;min-width:55px", "A", [0., 0., 55., 10.]),
            ("flex:0 2 60px", "B", [65., 0., 35., 10.]),
        ],
    },
    Case {
        name: "gap-ceiling",
        container: "gap:10px",
        size: [100., 10.],
        items: &[
            ("flex:1;max-width:20px", "A", [0., 0., 20., 10.]),
            ("flex:1", "B", [30., 0., 70., 10.]),
        ],
    },
    Case {
        name: "justify-rest",
        container: "justify-content:center",
        size: [100., 10.],
        items: &[
            ("flex:1;max-width:30px", "A", [20., 0., 30., 10.]),
            ("flex:1;max-width:30px", "B", [50., 0., 30., 10.]),
        ],
    },
    Case {
        name: "margin-rest",
        container: "",
        size: [100., 10.],
        items: &[(
            "flex:1;max-width:40px;margin:0 auto",
            "A",
            [30., 0., 40., 10.],
        )],
    },
    Case {
        name: "reverse-ceiling",
        container: "flex-direction:row-reverse",
        size: [100., 10.],
        items: &[
            ("flex:1;max-width:20px", "A", [80., 0., 20., 10.]),
            ("flex:1", "B", [0., 0., 80., 10.]),
        ],
    },
    Case {
        name: "break-floor",
        container: "flex-wrap:wrap",
        size: [100., 20.],
        items: &[
            ("width:20px;min-width:60px", "A", [0., 0., 60., 10.]),
            ("width:20px;min-width:60px", "B", [0., 10., 60., 10.]),
        ],
    },
    Case {
        name: "break-ceiling",
        container: "flex-wrap:wrap",
        size: [100., 10.],
        items: &[
            ("width:90px;max-width:50px", "A", [0., 0., 50., 10.]),
            ("width:90px;max-width:50px", "B", [50., 0., 50., 10.]),
        ],
    },
    Case {
        name: "break-grow",
        container: "flex-wrap:wrap;gap:5px",
        size: [100., 25.],
        items: &[
            ("flex:1 0 40px;max-width:45px", "A", [0., 0., 45., 10.]),
            ("flex:1 0 40px;max-width:45px", "B", [50., 0., 45., 10.]),
            ("flex:1 0 40px;max-width:45px", "C", [0., 15., 45., 10.]),
        ],
    },
    Case {
        name: "stretch-ceiling",
        container: "height:40px",
        size: [100., 40.],
        items: &[
            ("max-height:20px", "A", [0., 0., 10., 20.]),
            ("", "B", [10., 0., 10., 40.]),
        ],
    },
    Case {
        name: "center-floor",
        container: "height:40px;align-items:center",
        size: [100., 40.],
        items: &[("min-height:20px", "A", [0., 10., 10., 20.])],
    },
    Case {
        name: "line-floor",
        container: "min-height:40px;align-items:end",
        size: [100., 40.],
        items: &[("", "A", [0., 30., 10., 10.])],
    },
    Case {
        name: "lines-floor",
        container: "flex-wrap:wrap;min-height:60px",
        size: [100., 60.],
        items: &[
            ("", "ABCDEF", [0., 0., 60., 30.]),
            ("", "GHIJKL", [0., 30., 60., 30.]),
        ],
    },
    Case {
        name: "column-ceiling",
        container: "flex-direction:column;height:100px",
        size: [100., 100.],
        items: &[
            ("flex:1;max-height:30px", "A", [0., 0., 100., 30.]),
            ("flex:1", "B", [0., 30., 100., 70.]),
        ],
    },
    Case {
        name: "column-rest",
        container: "flex-direction:column;min-height:50px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("margin-top:auto", "B", [0., 40., 100., 10.]),
        ],
    },
    Case {
        name: "column-fill",
        container: "flex-direction:column;min-height:50px;gap:5px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("flex:1", "B", [0., 15., 100., 35.]),
        ],
    },
    Case {
        name: "column-press",
        container: "flex-direction:column;max-height:30px",
        size: [100., 30.],
        items: &[
            ("height:30px", "A", [0., 0., 100., 15.]),
            ("height:30px", "B", [0., 15., 100., 15.]),
        ],
    },
    Case {
        name: "column-width",
        container: "flex-direction:column;align-items:center",
        size: [100., 20.],
        items: &[
            ("max-width:40px", "ABCDEF", [30., 0., 40., 10.]),
            ("min-width:60px", "G", [20., 10., 60., 10.]),
        ],
    },
    Case {
        name: "column-zero",
        container: "flex-direction:column;height:20px",
        size: [100., 20.],
        items: &[
            (
                "flex:1;min-height:0;line-height:30px",
                "A",
                [0., 0., 100., 10.],
            ),
            ("flex:none", "B", [0., 10., 100., 10.]),
        ],
    },
    Case {
        name: "grid-floor",
        container: "display:grid;row-gap:10px;min-height:50px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 100., 20.]),
            ("", "B", [0., 30., 100., 20.]),
        ],
    },
];
