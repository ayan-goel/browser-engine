//! Contents of boxes that a row, column or grid stretches.
use super::Case;

pub const CASES: &[Case] = &[
    (
        "card rows end together",
        "<div style='display:flex'><div style='display:flex;flex-direction:column;width:100px'>a<i style='flex:1'>b</i><u>c</u></div><div>d<br>e<br>f<br>g</div></div>",
        &[
            ("a", 0.00, 9.5),
            ("b", 0.00, 29.5),
            ("c", 0.00, 69.5),
            ("d", 100.00, 9.5),
            ("e", 100.00, 29.5),
            ("f", 100.00, 49.5),
            ("g", 100.00, 69.5),
        ],
    ),
    (
        "auto margin in a card",
        "<div style='display:flex'><div style='display:flex;flex-direction:column;width:90px'>a<b style='margin-top:auto'>b</b></div><div>c<br>d<br>e</div></div>",
        &[
            ("a", 0.00, 9.5),
            ("b", 0.00, 49.5),
            ("c", 90.00, 9.5),
            ("d", 90.00, 29.5),
            ("e", 90.00, 49.5),
        ],
    ),
    (
        "centered in a taller row",
        "<div style='display:flex'><div style='display:flex;align-items:center;width:90px'><b>a</b></div><div>b<br>c<br>d</div></div>",
        &[
            ("a", 0.00, 29.5),
            ("b", 90.00, 9.5),
            ("c", 90.00, 29.5),
            ("d", 90.00, 49.5),
        ],
    ),
    (
        "page shell",
        "<div style='display:flex;flex-direction:column;min-height:300px'><b>a</b><main style='flex:1;display:flex;align-items:center;justify-content:center'><i>b</i></main><u>c</u></div>",
        &[("a", 0.00, 9.5), ("b", 296.00, 149.5), ("c", 0.00, 289.5)],
    ),
    (
        "nested page shell",
        "<div style='display:flex;flex-direction:column;min-height:300px'><div style='display:flex;flex-direction:column;flex:1'><div style='display:flex;flex-direction:column;flex:1'><main style='flex:1;display:flex;align-items:center'><i>a</i></main><b>b</b></div><u>c</u></div></div>",
        &[("a", 0.00, 129.5), ("b", 0.00, 269.5), ("c", 0.00, 289.5)],
    ),
    (
        "minimum height row",
        "<div style='display:flex;min-height:120px'><div style='display:flex;flex-direction:column;justify-content:space-between'><b>a</b><i>b</i></div></div>",
        &[("a", 0.00, 9.5), ("b", 0.00, 109.5)],
    ),
    (
        "grid cards",
        "<div style='display:grid;grid-template-columns:1fr 1fr'><div style='display:flex;flex-direction:column;'>a<b style='margin-top:auto'>b</b></div><div>c<br>d<br>e</div></div>",
        &[
            ("a", 0.00, 9.5),
            ("b", 0.00, 49.5),
            ("c", 300.00, 9.5),
            ("d", 300.00, 29.5),
            ("e", 300.00, 49.5),
        ],
    ),
    (
        "wrapped cards",
        "<div style='display:flex;flex-wrap:wrap'><div style='display:flex;flex-direction:column;width:250px'>a<b style='margin-top:auto'>b</b></div><div style='width:250px'>c<br>d<br>e</div><div style='width:250px'>f</div></div>",
        &[
            ("a", 0.00, 9.5),
            ("b", 0.00, 49.5),
            ("c", 250.00, 9.5),
            ("d", 250.00, 29.5),
            ("e", 250.00, 49.5),
            ("f", 0.00, 69.5),
        ],
    ),
    (
        "percentage in a stretched item",
        "<div style='display:flex'><div style='width:90px'><p style='margin:0;height:50%'>a</p>b</div><div>c<br>d<br>e<br>f</div></div>",
        &[
            ("a", 0.00, 9.5),
            ("b", 0.00, 49.5),
            ("c", 90.00, 9.5),
            ("d", 90.00, 29.5),
            ("e", 90.00, 49.5),
            ("f", 90.00, 69.5),
        ],
    ),
    (
        "percentage under a minimum",
        "<div style='display:flex;flex-direction:column;min-height:100px'><div style='flex:1'><p style='margin:0;height:50%'>a</p>b</div><i>c</i></div>",
        &[("a", 0.00, 9.5), ("b", 0.00, 29.5), ("c", 0.00, 89.5)],
    ),
    (
        "percentage in a definite column",
        "<div style='display:flex;flex-direction:column;height:100px'><div style='flex:1'><p style='margin:0;height:50%'>a</p>b</div><i>c</i></div>",
        &[("a", 0.00, 9.5), ("b", 0.00, 49.5), ("c", 0.00, 89.5)],
    ),
    (
        "start keeps its own height",
        "<div style='display:flex;align-items:flex-start'><div style='display:flex;flex-direction:column;width:90px'>a<b style='margin-top:auto'>b</b></div><div>c<br>d<br>e</div></div>",
        &[
            ("a", 0.00, 9.5),
            ("b", 0.00, 29.5),
            ("c", 90.00, 9.5),
            ("d", 90.00, 29.5),
            ("e", 90.00, 49.5),
        ],
    ),
];
