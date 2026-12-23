use super::Case;

pub const CASES: &[Case] = &[
    Case {
        name: "grow",
        container: "",
        size: [100., 10.],
        items: &[
            ("width:20px;height:10px;flex-grow:1", "", [0., 0., 35., 10.]),
            (
                "width:20px;height:10px;flex-grow:3",
                "",
                [35., 0., 65., 10.],
            ),
        ],
    },
    Case {
        name: "grow-fraction",
        container: "",
        size: [100., 10.],
        items: &[
            (
                "width:20px;height:10px;flex-grow:.25",
                "",
                [0., 0., 35., 10.],
            ),
            (
                "width:20px;height:10px;flex-grow:.25",
                "",
                [35., 0., 35., 10.],
            ),
        ],
    },
    Case {
        name: "shrink-weighted",
        container: "",
        size: [100., 10.],
        items: &[
            ("width:100px", "A", [0., 0., 75., 10.]),
            ("width:50px;flex-shrink:2", "B", [75., 0., 25., 10.]),
        ],
    },
    Case {
        name: "shrink-zero",
        container: "",
        size: [100., 10.],
        items: &[
            ("width:80px;flex-shrink:0", "A", [0., 0., 80., 10.]),
            ("width:60px", "B", [80., 0., 20., 10.]),
        ],
    },
    Case {
        name: "shrink-fraction",
        container: "",
        size: [100., 10.],
        items: &[("width:120px;flex-shrink:.5", "A", [0., 0., 110., 10.])],
    },
    Case {
        name: "basis",
        container: "",
        size: [100., 10.],
        items: &[
            ("width:80px;flex-basis:30px", "A", [0., 0., 30., 10.]),
            ("width:10px", "B", [30., 0., 10., 10.]),
        ],
    },
    Case {
        name: "basis-percent",
        container: "",
        size: [100., 10.],
        items: &[
            ("flex-basis:25%", "A", [0., 0., 25., 10.]),
            ("", "B", [25., 0., 10., 10.]),
        ],
    },
    Case {
        name: "basis-content",
        container: "",
        size: [100., 10.],
        items: &[
            ("width:80px;flex-basis:content", "AB", [0., 0., 20., 10.]),
            ("", "C", [20., 0., 10., 10.]),
        ],
    },
    Case {
        name: "equal",
        container: "",
        size: [100., 10.],
        items: &[
            ("flex:1", "A", [0., 0., 25., 10.]),
            ("flex:3", "B", [25., 0., 75., 10.]),
        ],
    },
    Case {
        name: "content-floor",
        container: "",
        size: [100., 10.],
        items: &[
            ("flex:1", "ABCDEF", [0., 0., 60., 10.]),
            ("flex:1", "G", [60., 0., 20., 10.]),
            ("flex:1", "H", [80., 0., 20., 10.]),
        ],
    },
    Case {
        name: "none-auto",
        container: "",
        size: [100., 10.],
        items: &[
            ("flex:none;width:30px", "A", [0., 0., 30., 10.]),
            ("flex:auto", "BC", [30., 0., 70., 10.]),
        ],
    },
    Case {
        name: "initial",
        container: "",
        size: [100., 10.],
        items: &[("flex:4;flex:initial;width:20px", "A", [0., 0., 20., 10.])],
    },
    Case {
        name: "content-box",
        container: "",
        size: [100., 10.],
        items: &[("flex:0 0 40px;padding:0 10px", "A", [0., 0., 60., 10.])],
    },
    Case {
        name: "border-box",
        container: "",
        size: [100., 10.],
        items: &[(
            "flex:0 0 40px;padding:0 10px;box-sizing:border-box",
            "A",
            [0., 0., 40., 10.],
        )],
    },
    Case {
        name: "grow-gap",
        container: "gap:10px;justify-content:end",
        size: [100., 10.],
        items: &[
            ("flex:1", "A", [0., 0., 45., 10.]),
            ("flex:1", "B", [55., 0., 45., 10.]),
        ],
    },
    Case {
        name: "grow-margin",
        container: "",
        size: [100., 10.],
        items: &[(
            "width:20px;flex-grow:.5;margin-left:auto",
            "A",
            [40., 0., 60., 10.],
        )],
    },
    Case {
        name: "recovery",
        container: "",
        size: [100., 10.],
        items: &[(
            "flex:0 0 30px;flex:1 1 1 1;flex-grow:-1",
            "A",
            [0., 0., 30., 10.],
        )],
    },
];
