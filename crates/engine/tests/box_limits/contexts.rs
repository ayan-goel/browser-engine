//! Track, table and cascade rows under the same metrics as the block cases.
use super::cases::Case;

pub const FLEX: [Case; 9] = [
    (
        "flex-maximum",
        "<div style='display:flex'><b style='width:500px;max-width:100px'></b><b style='width:300px'>A</b></div>",
        "<div style='display:flex'><b style='width:100px'></b><b style='width:200px'>A</b></div>",
    ),
    (
        "flex-minimum",
        "<div style='display:flex'><b style='width:300px;min-width:200px'></b><b style='width:300px'>A</b></div>",
        "<div style='display:flex'><b style='width:200px'></b><b style='width:100px'>A</b></div>",
    ),
    (
        "flex-grow-basis",
        "<div style='display:flex'><b style='width:50px;min-width:120px'>A</b><b>B</b></div>",
        "<div style='display:flex'><b style='width:120px'>A</b><b>B</b></div>",
    ),
    (
        "flex-zero",
        "<div style='display:flex;width:60px'><b style='min-width:0'>AAAAAA</b><b style='width:30px;min-width:30px'>B</b></div>",
        "<div style='display:flex;width:60px'><b style='width:30px'>AAAAAA</b><b style='width:30px'>B</b></div>",
    ),
    (
        "flex-line",
        "<div style='display:flex;min-height:60px'><b>A</b></div>",
        "<div style='display:flex;height:60px'><b>A</b></div>",
    ),
    (
        "flex-stretch",
        "<div style='display:flex;height:80px'><b style='max-height:30px'>A</b></div>",
        "<div style='display:flex;height:80px'><b style='height:30px'>A</b></div>",
    ),
    (
        "flex-cross",
        "<div style='display:flex'><b style='min-height:30px'>A</b><b>B</b></div>",
        "<div style='display:flex'><b style='height:30px'>A</b><b style='height:30px'>B</b></div>",
    ),
    (
        "flex-image",
        "<div style='display:flex;width:60px'><img style='max-width:100%'></div>",
        "<div style='display:flex;width:60px'><img style='width:60px;height:30px'></div>",
    ),
    (
        "flex-percent",
        "<div style='display:flex'><b style='max-width:25%'>AAAA BBBB</b><b>C</b></div>",
        "<div style='display:flex'><b style='width:75px'>AAAA BBBB</b><b>C</b></div>",
    ),
];

pub const GRID: [Case; 5] = [
    (
        "grid-width",
        "<div style='display:grid'><b style='max-width:100px'>A</b></div>",
        "<div style='display:grid'><b style='width:100px'>A</b></div>",
    ),
    (
        "grid-rows",
        "<div style='display:grid;min-height:80px'><b>A</b><b>B</b></div>",
        "<div style='display:grid;height:80px'><b>A</b><b>B</b></div>",
    ),
    (
        "grid-stretch",
        "<div style='display:grid;height:80px'><b style='max-height:30px'>A</b></div>",
        "<div style='display:grid;height:80px'><b style='height:30px'>A</b></div>",
    ),
    (
        "grid-image",
        "<div style='display:grid;width:60px'><img style='max-width:100%'></div>",
        "<div style='display:grid;width:60px'><img style='width:60px;height:30px'></div>",
    ),
    (
        "grid-centered",
        "<div style='display:grid'><b style='margin:0 auto;max-width:50px'>AB CD EF</b></div>",
        "<div style='display:grid'><b style='margin:0 125px;width:50px'>AB CD EF</b></div>",
    ),
];

pub const TABLES: [Case; 7] = [
    (
        "table-maximum",
        "<t style='max-width:100px'><c>AAAA BBBB CCCC</c></t>",
        "<t style='width:100px'><c>AAAA BBBB CCCC</c></t>",
    ),
    (
        "table-minimum",
        "<t style='min-width:200px;min-height:50px'><c>AB</c></t>",
        "<t style='width:200px;height:50px'><c>AB</c></t>",
    ),
    (
        "table-content",
        "<t style='max-width:20px;max-height:5px'><c>AAAA</c></t>",
        "<t style='width:40px'><c>AAAA</c></t>",
    ),
    (
        "cell-maximum",
        "<t><c style='max-width:50px'>AB CD EF</c><c>A</c></t>",
        "<t style='width:60px'><c style='width:50px'>AB CD EF</c><c>A</c></t>",
    ),
    (
        "cell-minimum",
        "<t><c style='min-width:50px'>A</c><c>B</c></t>",
        "<t><c style='width:50px'>A</c><c>B</c></t>",
    ),
    (
        "cell-block",
        "<t><c><div style='max-width:50px'>AB CD EF</div></c></t>",
        "<t style='width:50px'><c><div>AB CD EF</div></c></t>",
    ),
    (
        "cell-image",
        "<t style='width:60px'><c><img style='max-width:100%'></c></t>",
        "<t style='width:60px'><c><img style='width:60px;height:30px'></c></t>",
    ),
];

pub const CASCADE: [Case; 8] = [
    (
        "inherit",
        "<div style='max-width:50%'><div style='max-width:inherit'>A</div></div>",
        "<div style='width:150px'><div style='width:75px'>A</div></div>",
    ),
    (
        "reset",
        "<div style='max-width:50px;max-width:initial;min-height:90px;min-height:unset'>A</div>",
        "<div>A</div>",
    ),
    (
        "important",
        "<div style='max-width:50px!important;max-width:90px'>A</div>",
        "<div style='width:50px'>A</div>",
    ),
    (
        "variable",
        "<div style='--w:50%;max-width:var(--w);min-height:var(--none,30px)'>A</div>",
        "<div style='width:150px;height:30px'>A</div>",
    ),
    (
        "variable-calc",
        "<div style='--gap:40px;max-width:calc(100% - var(--gap))'>A</div>",
        "<div style='width:260px'>A</div>",
    ),
    (
        "variable-invalid",
        "<div style='max-width:50px;max-width:var(--none)'>A</div>",
        "<div>A</div>",
    ),
    (
        "wrong-keyword",
        "<div style='max-width:50px;max-width:auto;min-height:30px;min-height:none'>A</div>",
        "<div style='width:50px;height:30px'>A</div>",
    ),
    (
        "malformed",
        "<div style='max-width:50px;max-width:-1px;max-width:60px 70px;max-width:min(1px,,2px)'>A</div>",
        "<div style='width:50px'>A</div>",
    ),
];
