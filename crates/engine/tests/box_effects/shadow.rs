//! Hard shadows equal a plain box at the hand-computed rectangle. A final
//! spacer keeps both pages the same height.
use super::Case;

macro_rules! case {
    ($name:literal, $effect:literal, $plain:literal) => {
        Case {
            name: $name,
            effect: $effect,
            plain: $plain,
        }
    };
}

pub(super) const CASES: &[Case] = &[
    case!(
        "offset",
        "<b style='margin:10px 0 0 10px;box-shadow:5px 3px red'></b><p style='height:20px'></p>",
        "<i style='margin:13px 0 0 15px'></i><b style='margin:-23px 0 0 10px'></b><p style='height:20px'></p>"
    ),
    case!(
        "spread",
        "<b style='margin:10px 0 0 10px;box-shadow:0 0 0 4px red'></b><p style='height:20px'></p>",
        "<i style='margin:6px 0 0 6px;width:48px;height:28px'></i><b style='margin:-24px 0 0 10px'></b><p style='height:20px'></p>"
    ),
    case!(
        "negative spread",
        "<b style='margin:10px 0 0 10px;box-shadow:20px 0 0 -5px red'></b>",
        "<i style='margin:15px 0 0 35px;width:30px;height:10px'></i><b style='margin:-15px 0 0 10px'></b>"
    ),
    case!(
        "current color",
        "<b style='margin:10px 0 0 10px;color:red;box-shadow:.5em 3px'></b><p style='height:20px'></p>",
        "<i style='margin:13px 0 0 18px'></i><b style='margin:-23px 0 0 10px'></b><p style='height:20px'></p>"
    ),
    case!(
        "first layer on top",
        "<b style='margin:10px 0 0 10px;background:lime;box-shadow:red 4px 0,8px 0 black'></b>",
        "<b style='margin:10px 0 0 18px'></b><i style='margin:-20px 0 0 14px'></i><b style='margin:-20px 0 0 10px;background:lime'></b>"
    ),
    case!(
        "hole",
        "<b style='margin:10px 0 0 10px;background:none;box-shadow:0 0 0 4px red'></b><p style='height:9px'></p>",
        "<b style='margin:6px 0 -4px 6px;background:none;border:4px solid red'></b><p style='height:9px'></p>"
    ),
    case!(
        "rounded",
        "<b style='margin:5px 0 0 5px;border-radius:5px;box-shadow:0 0 0 5px red'></b><p style='height:9px'></p>",
        "<i style='width:50px;height:30px;border-radius:10px'></i><b style='margin:-25px 0 0 5px;border-radius:5px'></b><p style='height:9px'></p>"
    ),
    case!(
        "small radius",
        "<b style='margin:5px 0 0 5px;border-radius:2px;box-shadow:0 0 0 4px red'></b><p style='height:9px'></p>",
        "<i style='margin:1px 0 0 1px;width:48px;height:28px;border-radius:5.5px'></i><b style='margin:-24px 0 0 5px;border-radius:2px'></b><p style='height:9px'></p>"
    ),
    case!(
        "scaled",
        "<b style='margin:30px 0 0 30px;transform:scale(2);box-shadow:5px 3px red'></b><p style='height:40px'></p>",
        "<i style='margin:26px 0 0 20px;width:80px;height:40px'></i><b style='margin:-46px 0 0 10px;width:80px;height:40px'></b><p style='margin-top:-10px;height:40px'></p>"
    ),
    case!(
        "shadowed flex item",
        "<div style='display:flex'><b style='margin:10px 0 0 10px;box-shadow:5px 3px red'></b></div><p style='height:20px'></p>",
        "<i style='margin:13px 0 0 15px'></i><b style='margin:-23px 0 0 10px'></b><p style='height:20px'></p>"
    ),
    case!(
        "shadowed grid items",
        "<div style='display:grid;grid-template-columns:80px 80px'>\
         <b style='margin:10px 0 0 10px;box-shadow:5px 3px red'></b>\
         <b style='visibility:hidden;box-shadow:5px 3px red'></b></div><p style='height:20px'></p>",
        "<i style='margin:13px 0 0 15px'></i><b style='margin:-23px 0 0 10px'></b><p style='height:20px'></p>"
    ),
    case!(
        "faded with its box",
        "<b style='margin:10px 0 0 10px;opacity:.2;box-shadow:5px 3px red'></b><p style='height:20px'></p>",
        "<i style='margin:13px 0 0 15px;background:#fcc'></i><b style='margin:-23px 0 0 10px;background:#ccc'></b><p style='height:20px'></p>"
    ),
    case!(
        "clipped by its parent",
        "<div style='overflow:hidden;width:52px;height:40px'><b style='margin:10px 0 0 10px;box-shadow:5px 3px red'></b></div>",
        "<div style='overflow:hidden;width:52px;height:40px'><i style='margin:13px 0 0 15px'></i><b style='margin:-23px 0 0 10px'></b></div>"
    ),
    case!(
        "no hit",
        "<a href=x><i></i></a><b style='margin-top:10px;box-shadow:0 -20px red'></b>",
        "<a href=x><i></i></a><i style='height:10px'></i><b></b>"
    ),
    case!(
        "narrow box",
        "<b style='width:0;height:2px;box-shadow:10px 10px 0 5px red'></b><p style='height:30px'></p>",
        "<i style='margin:5px 0 0 5px;width:10px;height:12px'></i><p style='margin-top:-15px;height:30px'></p>"
    ),
    case!(
        "over an earlier sibling",
        "<i></i><b style='margin-top:5px;box-shadow:0 -10px lime'></b>",
        "<i></i><b style='margin-top:-5px;background:lime'></b><b style='margin-top:-10px'></b>"
    ),
    case!(
        "generated card",
        "<style>p::before{content:'';display:block;height:10px;margin-left:10px;width:10px;box-shadow:10px 0 red}</style><p></p>",
        "<i style='margin-left:20px;width:10px;height:10px'></i>"
    ),
];
