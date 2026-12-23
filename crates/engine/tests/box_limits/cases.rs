//! Each limited fragment has a control with explicit used geometry. The
//! viewport is 300 px and every letter advances 10 px on a 20 px line.
//! Images are 100 by 50 px.
pub type Case = (&'static str, &'static str, &'static str);

pub const BLOCKS: [Case; 14] = [
    (
        "column",
        "<div style='max-width:200px;margin:0 auto'>AB CD</div>",
        "<div style='width:200px;margin:0 50px'>AB CD</div>",
    ),
    (
        "loose",
        "<div style='max-width:400px'>AB CD</div>",
        "<div style='width:300px'>AB CD</div>",
    ),
    (
        "percent",
        "<div style='max-width:50%'>AAAAAAAA BBBBBBBB</div>",
        "<div style='width:150px'>AAAAAAAA BBBBBBBB</div>",
    ),
    (
        "calc",
        "<div style='font-size:10px;max-width:calc(100% - 4em)'>AB</div>",
        "<div style='font-size:10px;width:260px'>AB</div>",
    ),
    (
        "relative",
        "<div style='font-size:10px;max-width:20em'>AB</div>",
        "<div style='font-size:10px;width:200px'>AB</div>",
    ),
    (
        "minimum",
        "<div style='width:50px;min-width:50%'>AB CD EF</div>",
        "<div style='width:150px'>AB CD EF</div>",
    ),
    (
        "conflict",
        "<div style='width:100px;max-width:80px;min-width:120px'>AB</div>",
        "<div style='width:120px'>AB</div>",
    ),
    (
        "border-box",
        "<div style='box-sizing:border-box;max-width:200px;padding:0 20px;border:5px solid red'>AB</div>",
        "<div style='width:150px;padding:0 20px;border:5px solid red'>AB</div>",
    ),
    (
        "content-box",
        "<div style='max-width:200px;padding:0 20px'>AB</div>",
        "<div style='width:200px;padding:0 20px'>AB</div>",
    ),
    (
        "floor",
        "<div style='box-sizing:border-box;max-width:10px;padding:0 20px'>AB</div>",
        "<div style='width:0;padding:0 20px'>AB</div>",
    ),
    (
        "trailing",
        "<div style='max-width:100px;margin-left:auto'>AB</div>",
        "<div style='width:100px;margin-left:200px'>AB</div>",
    ),
    (
        "nested-percent",
        "<div style='max-width:200px'><div style='width:50%'>AB</div></div>",
        "<div style='width:200px'><div style='width:100px'>AB</div></div>",
    ),
    (
        "definite",
        "<div style='width:90%;max-width:100px'>AB</div>",
        "<div style='width:100px'>AB</div>",
    ),
    (
        "inline",
        "<span style='max-width:10px;min-height:90px'>AB CD</span>",
        "<span>AB CD</span>",
    ),
];

pub const HEIGHTS: [Case; 11] = [
    (
        "grow",
        "<div style='min-height:50px'>AB</div>",
        "<div style='height:50px'>AB</div>",
    ),
    (
        "cap",
        "<div style='max-height:10px'>AB</div>",
        "<div style='height:10px'>AB</div>",
    ),
    (
        "definite-parent",
        "<div style='height:100px'><div style='min-height:50%'>AB</div></div>",
        "<div style='height:100px'><div style='height:50px'>AB</div></div>",
    ),
    (
        "indefinite-minimum",
        "<div><div style='min-height:50%'>AB</div></div>",
        "<div><div style='height:20px'>AB</div></div>",
    ),
    (
        "indefinite-maximum",
        "<div><div style='max-height:calc(1% + 1px)'>AB</div></div>",
        "<div><div style='height:20px'>AB</div></div>",
    ),
    (
        "height-conflict",
        "<div style='height:90px;min-height:60px;max-height:30px'>AB</div>",
        "<div style='height:60px'>AB</div>",
    ),
    (
        "height-border-box",
        "<div style='box-sizing:border-box;min-height:50px;padding:10px'>AB</div>",
        "<div style='height:30px;padding:10px'>AB</div>",
    ),
    (
        "empty-separates",
        "<div style='min-height:5px;margin:10px 0'></div>",
        "<div style='height:5px;margin:10px 0'></div>",
    ),
    (
        "zero-collapses",
        "<div style='min-height:0;margin:10px 0'></div>",
        "<div style='margin:10px 0'></div>",
    ),
    (
        "scrollport",
        "<div style='overflow:hidden;max-height:30px'>AB<br>CD<br>EF</div>",
        "<div style='overflow:hidden;height:30px'>AB<br>CD<br>EF</div>",
    ),
    (
        "definite-child",
        "<div style='height:100px;max-height:40px'><div style='height:50%'>AB</div></div>",
        "<div style='height:40px'><div style='height:20px'>AB</div></div>",
    ),
];

pub const SHRINK_TO_FIT: [Case; 7] = [
    (
        "float",
        "<div style='float:left;max-width:50px'>AB CD EF</div>",
        "<div style='float:left;width:50px'>AB CD EF</div>",
    ),
    (
        "float-minimum",
        "<div style='float:right;min-width:120px;min-height:30px'>AB</div>",
        "<div style='float:right;width:120px;height:30px'>AB</div>",
    ),
    (
        "atomic",
        "<span style='display:inline-block;max-width:25%'>AAAA BBBB</span>",
        "<span style='display:inline-block;width:75px'>AAAA BBBB</span>",
    ),
    (
        "atomic-height",
        "<span style='display:inline-block;max-height:15px'>AB</span>",
        "<span style='display:inline-block;height:15px'>AB</span>",
    ),
    (
        "absolute",
        "<div style='position:absolute;max-width:50px'>AB CD EF</div>",
        "<div style='position:absolute;width:50px'>AB CD EF</div>",
    ),
    (
        "contribution",
        "<div style='float:left'><div style='max-width:60px'>AB CD EF</div></div>",
        "<div style='float:left;width:60px'><div>AB CD EF</div></div>",
    ),
    (
        "cyclic",
        "<div style='float:left'><div style='max-width:50%'>AAAA BBBB</div></div>",
        "<div style='float:left;width:90px'><div style='width:45px'>AAAA BBBB</div></div>",
    ),
];

pub const IMAGES: [Case; 11] = [
    (
        "fluid",
        "<div style='width:60px'><img style='max-width:100%'></div>",
        "<div style='width:60px'><img style='width:60px;height:30px'></div>",
    ),
    (
        "attributes",
        "<div style='width:60px'><img width=200 height=100 style='max-width:100%;height:auto'></div>",
        "<div style='width:60px'><img style='width:60px;height:30px'></div>",
    ),
    (
        "fixed-height",
        "<img width=200 height=100 style='max-width:50px'>",
        "<img style='width:50px;height:100px'>",
    ),
    (
        "short",
        "<img style='max-height:25px'>",
        "<img style='width:50px;height:25px'>",
    ),
    (
        "both-maxima",
        "<img style='max-width:80px;max-height:10px'>",
        "<img style='width:20px;height:10px'>",
    ),
    (
        "enlarge",
        "<img style='min-width:200px;min-height:60px'>",
        "<img style='width:200px;height:100px'>",
    ),
    (
        "opposed",
        "<img style='min-width:120px;max-height:30px'>",
        "<img style='width:120px;height:30px'>",
    ),
    (
        "block-image",
        "<img style='display:block;box-sizing:border-box;padding:10px;max-width:60px'>",
        "<img style='display:block;padding:10px;width:40px;height:20px'>",
    ),
    (
        "one-declared",
        "<img style='width:80px;max-height:10px'>",
        "<img style='width:80px;height:10px'>",
    ),
    (
        "float-image",
        "<div style='width:60px'><div style='float:left'><img style='max-width:100%'></div></div>",
        "<div style='width:60px'><div style='float:left;width:60px'><img style='width:60px;height:30px'></div></div>",
    ),
    (
        "control",
        "<div style='width:60px'><input style='max-width:100%;border:0'></div>",
        "<div style='width:60px'><input style='width:60px;border:0'></div>",
    ),
];
