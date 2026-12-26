//! Drawings and frames against empty boxes of a written size.
use super::*;

const STANDARD: &str = "<!doctype html><style>body{margin:0;font:16px/20px serif}\
    svg,iframe,i{background:lime}i{display:inline-block;vertical-align:bottom}</style>";

const CASES: [Case; 18] = [
    (
        "size",
        "<svg width=24 height=12><path d=a /></svg>",
        "<div style='height:20px'><div style='height:3.3984375px'></div>\
         <div style='width:24px;height:12px;background:lime'></div></div>",
    ),
    (
        "default size",
        "<svg style='display:block'></svg>A",
        "<div style='width:300px;height:150px;background:lime'></div>A",
    ),
    (
        "shape only",
        "<svg style='display:block' viewBox='0 0 4 1'></svg>A",
        "<div style='background:lime'><div style='width:100%;padding-top:25%'></div></div>A",
    ),
    (
        "shape and width",
        "<svg style='display:block' width=80 viewBox='0 0 4 1'></svg>A",
        "<div style='width:80px;height:20px;background:lime'></div>A",
    ),
    (
        "shape and height",
        "<svg style='display:block' height=30 viewBox='0 0 4 1'></svg>A",
        "<div style='width:120px;height:30px;background:lime'></div>A",
    ),
    (
        "width in a rule",
        "<style>svg{width:48px;height:auto}</style><svg style='display:block' width=24 height=12></svg>A",
        "<div style='width:48px;height:24px;background:lime'></div>A",
    ),
    (
        "relative size",
        "<svg style='display:block' width='50%' height=2em></svg>A",
        "<div style='width:50%;height:32px;background:lime'></div>A",
    ),
    (
        "limits",
        "<style>svg{max-width:100px}</style><svg style='display:block' width=200 height=50></svg>A",
        "<div style='width:100px;height:50px;background:lime'></div>A",
    ),
    (
        "unreadable size",
        "<svg style='display:block' width=wide height=-3></svg>A",
        "<div style='width:300px;height:150px;background:lime'></div>A",
    ),
    (
        "shapes and text stay out",
        "A<svg style='display:block' width=20 height=20><text>B</text><g>C</g><foreignObject><p>D</p></foreignObject>E</svg>F",
        "A<div style='width:20px;height:20px;background:lime'></div>F",
    ),
    (
        "hidden",
        "A<svg style='display:none' width=20 height=20></svg>B",
        "AB",
    ),
    (
        "in a flex row",
        "<main style='display:flex'><svg width=30 height=10></svg><b>A</b></main>",
        "<main style='display:flex'><div style='width:30px;height:10px;background:lime'></div><b>A</b></main>",
    ),
    (
        "in a cell",
        "<table><td><svg style='display:block' width=30 height=10></svg><td>A</table>",
        "<table><tr><td><div style='width:30px;height:10px;background:lime'></div></td><td>A</td></tr></table>",
    ),
    (
        "floating",
        "<svg style='float:right' width=30 height=10></svg>A",
        "<div style='float:right;width:30px;height:10px;background:lime'></div>A",
    ),
    (
        "page style inside a drawing",
        "<svg style='display:block' width=20 height=20><style>b{color:red}</style></svg><b>A</b>",
        "<div style='width:20px;height:20px;background:lime'></div><b>A</b>",
    ),
    (
        "frame",
        "<iframe src=a style='display:block'><p>B</iframe>A",
        "<div style='width:300px;height:150px;border:2px solid black;background:lime'></div>A",
    ),
    (
        "frame attributes",
        "<iframe width=60 height='40' frameborder=0 style='display:block'></iframe>A",
        "<div style='width:60px;height:40px;background:lime'></div>A",
    ),
    (
        "formula",
        "<math><mi>x</mi><mo>+</mo><mn>1</mn><annotation>B</annotation></math>",
        "x+1",
    ),
];

#[test]
fn graphic_pairs() {
    check(&CASES, (STANDARD, STANDARD));
}
