//! A hidden box keeps its space. The plain page reserves the same space
//! with an empty box.
use super::{Case, render};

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
        "hidden block",
        "<b></b><i style='visibility:hidden'></i><b></b>",
        "<b></b><i style='background:none'></i><b></b>"
    ),
    case!(
        "hidden text",
        "<p>a<span style='visibility:hidden'>bcd</span>e</p>",
        "<p>a<span style='padding-left:30px'></span>e</p>"
    ),
    case!(
        "visible descendant",
        "<div style='visibility:hidden;background:red'>ab<span style='visibility:visible'>c</span></div>",
        "<div><span style='padding-left:20px'></span>c</div>"
    ),
    case!(
        "hidden link",
        "<a href=x style='visibility:hidden;display:block;border:2px solid;height:10px'></a><a href=y>go</a>",
        "<div style='height:14px'></div><a href=y>go</a>"
    ),
    case!(
        "inherited through contents",
        "<div style='visibility:hidden;display:contents'><i></i></div><b></b>",
        "<i style='background:none'></i><b></b>"
    ),
    case!(
        "covers nothing",
        "<a href=x><b></b></a><i style='visibility:hidden;margin-top:-20px'></i>",
        "<a href=x><b></b></a>"
    ),
    case!(
        "controls",
        "<input style='visibility:hidden;display:block;width:50px;height:20px;box-sizing:border-box' value=v><b></b>",
        "<div style='height:20px'></div><b></b>"
    ),
    case!(
        "flex item",
        "<div style='display:flex'><b></b><i style='visibility:hidden'>x</i><b></b></div>",
        "<div style='display:flex'><b></b><i style='background:none'></i><b></b></div>"
    ),
    case!(
        "table cell",
        "<style>u{display:table-cell;vertical-align:top}</style><main style='display:table'><u><b></b></u>\
         <u style='visibility:hidden;background:red;border:1px solid'>ab</u><u><b></b></u></main>",
        "<style>u{display:table-cell;vertical-align:top}</style><main style='display:table'><u><b></b></u>\
         <u style='padding:1px'><div style='width:20px;height:20px'></div></u><u><b></b></u></main>"
    ),
    case!(
        "collapsed border",
        "<div style='display:table;border-collapse:collapse'>\
         <div style='display:table-cell;border:4px solid red;visibility:hidden'><b></b></div></div>",
        "<div style='padding:4px'><b style='background:none'></b></div>"
    ),
    case!(
        "list marker",
        "<div style='margin-left:40px;display:list-item;visibility:hidden'>a</div><b></b>",
        "<div style='height:20px'></div><b></b>"
    ),
    case!(
        "generated box",
        "<style>p::before{content:'no';visibility:hidden}</style><p>a</p>",
        "<p><span style='padding-left:20px'></span>a</p>"
    ),
    case!(
        "clipping owner",
        "<div style='overflow:hidden;visibility:hidden;height:30px;background:red'>\
         <b style='visibility:visible;height:50px'></b></div>",
        "<b style='height:30px'></b>"
    ),
];

#[test]
fn unsupported_values_leave_the_earlier_declaration() {
    for (value, runs) in [
        ("hidden", 0),
        ("HIDDEN", 0),
        ("visible", 1),
        ("initial", 1),
        ("unset", 0),
        ("inherit", 0),
        ("collapse", 0),
        ("hidden visible", 0),
    ] {
        let page = format!("<p style='visibility:hidden'><q style='visibility:{value}'>a</q></p>");
        assert_eq!(render(&page).runs.len(), runs, "{value}");
    }
    // The tag shares a byte with alignment and wrapping.
    let page = "<p style='text-align:end;overflow-wrap:break-word;visibility:hidden'>\
        <q style='visibility:visible'>aaaaaaaaaaaaaaaaab</q></p>";
    let scene = render(page);
    assert_eq!((scene.runs.len(), scene.runs[1].x), (2, 140.));
}
