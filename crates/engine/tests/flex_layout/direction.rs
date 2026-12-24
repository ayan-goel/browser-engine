use super::Case;

pub const CASES: &[Case] = &[
    Case {
        name: "column",
        container: "flex-direction:column",
        size: [100., 20.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("", "B", [0., 10., 100., 10.]),
        ],
    },
    Case {
        name: "column-gap",
        container: "flex-direction:column;gap:6px 50px",
        size: [100., 26.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("", "B", [0., 16., 100., 10.]),
        ],
    },
    Case {
        name: "column-grow",
        container: "flex-direction:column;height:60px",
        size: [100., 60.],
        items: &[
            ("flex:1", "A", [0., 0., 100., 20.]),
            ("flex:2", "B", [0., 20., 100., 40.]),
        ],
    },
    Case {
        name: "column-shrink",
        container: "flex-direction:column;height:40px",
        size: [100., 40.],
        items: &[
            ("height:40px", "A", [0., 0., 100., 20.]),
            ("height:40px", "B", [0., 20., 100., 20.]),
        ],
    },
    Case {
        name: "column-floor",
        container: "flex-direction:column;height:40px",
        size: [100., 40.],
        items: &[
            ("flex:1;line-height:30px", "A", [0., 0., 100., 30.]),
            ("flex:1", "B", [0., 30., 100., 10.]),
        ],
    },
    Case {
        name: "column-between",
        container: "flex-direction:column;height:60px;justify-content:space-between",
        size: [100., 60.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("", "B", [0., 50., 100., 10.]),
        ],
    },
    Case {
        name: "column-overflow",
        container: "flex-direction:column;height:10px;justify-content:center",
        size: [100., 10.],
        items: &[
            ("", "A", [0., -5., 100., 10.]),
            ("", "B", [0., 5., 100., 10.]),
        ],
    },
    Case {
        name: "column-center",
        container: "flex-direction:column;align-items:center",
        size: [100., 20.],
        items: &[
            ("", "ABC", [35., 0., 30., 10.]),
            ("width:20px", "D", [40., 10., 20., 10.]),
        ],
    },
    Case {
        name: "column-self",
        container: "flex-direction:column;align-items:start",
        size: [100., 20.],
        items: &[
            ("align-self:end", "A", [90., 0., 10., 10.]),
            ("align-self:stretch", "B", [0., 10., 100., 10.]),
        ],
    },
    Case {
        name: "column-footer",
        container: "flex-direction:column;height:50px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 0., 100., 10.]),
            ("margin-top:auto", "B", [0., 40., 100., 10.]),
        ],
    },
    Case {
        name: "column-margins",
        container: "flex-direction:column",
        size: [100., 10.],
        items: &[("margin:0 auto", "AB", [40., 0., 20., 10.])],
    },
    Case {
        name: "column-basis",
        container: "flex-direction:column;height:50px",
        size: [100., 50.],
        items: &[
            ("flex-basis:40%", "A", [0., 0., 100., 20.]),
            ("flex:0 0 15px", "B", [0., 20., 100., 15.]),
        ],
    },
    Case {
        name: "row-reverse",
        container: "flex-direction:row-reverse;gap:5px",
        size: [100., 10.],
        items: &[
            ("width:20px;height:10px", "A", [80., 0., 20., 10.]),
            ("width:20px;height:10px", "B", [55., 0., 20., 10.]),
        ],
    },
    Case {
        name: "reverse-start",
        container: "flex-direction:row-reverse;justify-content:start",
        size: [100., 10.],
        items: &[
            ("width:20px;height:10px", "A", [20., 0., 20., 10.]),
            ("width:20px;height:10px", "B", [0., 0., 20., 10.]),
        ],
    },
    Case {
        name: "reverse-margin",
        container: "flex-direction:row-reverse",
        size: [100., 10.],
        items: &[
            (
                "width:20px;height:10px;margin-left:auto",
                "A",
                [80., 0., 20., 10.],
            ),
            ("width:20px;height:10px", "B", [0., 0., 20., 10.]),
        ],
    },
    Case {
        name: "reverse-overlap",
        container: "flex-direction:row-reverse",
        size: [100., 10.],
        items: &[
            ("width:20px;height:10px", "A", [80., 0., 20., 10.]),
            (
                "width:20px;height:10px;margin-right:-10px",
                "B",
                [70., 0., 20., 10.],
            ),
        ],
    },
    Case {
        name: "reverse-evenly",
        container: "flex-direction:row-reverse;justify-content:space-evenly",
        size: [100., 10.],
        items: &[
            ("width:20px;height:10px", "A", [60., 0., 20., 10.]),
            ("width:20px;height:10px", "B", [20., 0., 20., 10.]),
        ],
    },
    Case {
        name: "column-reverse",
        container: "flex-direction:column-reverse",
        size: [100., 20.],
        items: &[
            ("", "A", [0., 10., 100., 10.]),
            ("", "B", [0., 0., 100., 10.]),
        ],
    },
    Case {
        name: "reverse-definite",
        container: "flex-direction:column-reverse;height:50px",
        size: [100., 50.],
        items: &[
            ("", "A", [0., 40., 100., 10.]),
            ("", "B", [0., 30., 100., 10.]),
        ],
    },
];
