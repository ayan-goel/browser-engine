//! Elements without attributes.
use super::*;

const CASES: [Case; 28] = [
    (
        "table",
        "<table><tr><td>A</td><td>BB</td></tr><tr><td>CCC</td><td>D</td></tr></table>",
        "<t><r><c>A</c><c>BB</c></r><r><c>CCC</c><c>D</c></r></t>",
    ),
    (
        "row groups",
        "<table><tfoot><tr><td>F</td></tr></tfoot><tbody><tr><td>B</td></tr></tbody>\
         <thead><tr><th>H</th></tr></thead></table>",
        "<t><r><h>H</h></r><r><c>B</c></r><r><c>F</c></r></t>",
    ),
    (
        "heading cell",
        "<table><tr><td>wide text</td></tr><tr><th>H</th></tr></table>",
        "<t><r><c>wide text</c></r><r><h>H</h></r></t>",
    ),
    (
        "heading keeps a chosen alignment",
        "<table style='text-align:right'><tr><td>wide text</td></tr><tr><th>H</th></tr></table>",
        "<t style='text-align:right'><r><c>wide text</c></r><r><h style='text-align:right'>H</h></r></t>",
    ),
    (
        "middle",
        "<table><tr><td><div style='height:60px'>A</div></td><td>B</td></tr></table>",
        "<t><r><c><div style='height:60px'>A</div></c><c>B</c></r></t>",
    ),
    (
        "row passes its alignment down",
        "<table><tr style='vertical-align:bottom'><td><div style='height:60px'>A</div></td><td>B</td></tr></table>",
        "<t><r><c><div style='height:60px'>A</div></c><c style='vertical-align:bottom'>B</c></r></t>",
    ),
    (
        "group passes its alignment down",
        "<table><tbody style='vertical-align:top'><tr><td><div style='height:60px'>A</div></td><td>B</td></tr></tbody></table>",
        "<t><r><c><div style='height:60px'>A</div></c><c style='vertical-align:top'>B</c></r></t>",
    ),
    (
        "other cells keep the CSS baseline",
        "<div style='display:table'><p style='display:table-cell;padding-top:15px'>A</p>\
         <p style='display:table-cell'>B</p></div>",
        "<t style='border-spacing:0'><c style='padding:15px 0 0;vertical-align:baseline'>A</c>\
         <c style='padding:0;vertical-align:baseline'>B</c></t>",
    ),
    (
        "caption",
        "<table><caption>C C</caption><tr><td>wide text</td></tr></table>",
        "<t><n>C C</n><r><c>wide text</c></r></t>",
    ),
    (
        "columns",
        "<table><colgroup style='background:lime'><col style='width:50px'><col style='background:aqua'></colgroup>\
         <tr><td>A</td><td>B</td></tr></table>",
        "<t><q style='background:lime'><k style='width:50px'></k><k style='background:aqua'></k></q>\
         <r><c>A</c><c>B</c></r></t>",
    ),
    (
        "border box",
        "<table style='width:120px;border:4px solid blue;padding:6px'><tr><td>A</td></tr></table>",
        "<t style='box-sizing:content-box;width:100px;border:4px solid blue;padding:6px'><r><c>A</c></r></t>",
    ),
    (
        "spacing and indentation stop at the table",
        "<main style='border-spacing:9px;border-collapse:collapse;text-indent:30px'>x\
         <table><tr><td>A</td></tr></table></main>",
        "<main style='text-indent:30px'>x<t style='text-indent:0'><r><c>A</c></r></t></main>",
    ),
    (
        "nested",
        "<table><tr><th>H<table><tr><td>A</td></tr></table></th></tr></table>",
        "<t><r><h>H<t><r><c>A</c></r></t></h></r></t>",
    ),
    (
        "rows without a table",
        "<tr><td>A</td><td>B</td></tr>",
        "AB",
    ),
    (
        "center",
        "<center>A<div>BB</div></center>",
        "<d style='text-align:center'>A<d>BB</d></d>",
    ),
    (
        "rule",
        "A<hr>B<hr style='width:40px'>",
        "A<d style='margin:8px 0;border:1px solid gray'></d>B\
         <d style='margin:8px auto;border:1px solid gray;width:40px'></d>",
    ),
    (
        "rule color",
        "A<hr style='color:red'>",
        "A<d style='margin:8px 0;border:1px solid red'></d>",
    ),
    (
        "field set",
        "<fieldset><legend>L</legend>A</fieldset>",
        // The border runs through the middle of the 20 px title.
        "<d style='margin:9px 2px 0;border:2px solid silver;padding:0 12px 10px'>\
         <d style='margin-top:-11px'><x style='padding:0 2px;background:white'>L</x></d><d style='height:5.6px'></d>A</d>",
    ),
    (
        "sub and sup",
        "H<sub>2</sub>O<sup>x</sup>",
        "H<x style='font-size:.8333333333333334em;line-height:normal;vertical-align:sub'>2</x>O\
         <x style='font-size:.8333333333333334em;line-height:normal;vertical-align:super'>x</x>",
    ),
    (
        "small and big",
        "<small>s</small><big>b</big>",
        "<x style='font-size:.8333333333333334em'>s</x><x style='font-size:1.2em'>b</x>",
    ),
    (
        "nested small",
        "<small>s<small>t</small></small>",
        "<x style='font-size:.8333333333333334em'>s<x style='font-size:.8333333333333334em'>t</x></x>",
    ),
    (
        "mark",
        "<div style='color:red'>a <mark>b</mark></div>",
        "<d style='color:red'>a <x style='color:black;background:yellow'>b</x></d>",
    ),
    (
        "underline and keys",
        "<u>a</u> <kbd>b</kbd>",
        "<x style='text-decoration:underline'>a</x> <x style='font-family:monospace'>b</x>",
    ),
    (
        "definitions",
        "A<dl><dt>T</dt><dd>D</dd></dl>B",
        "A<d style='margin:16px 0'><d>T</d><d style='margin-left:40px'>D</d></d>B",
    ),
    (
        "figure",
        "A<figure>F<figcaption>C</figcaption></figure>B",
        "A<d style='margin:16px 40px'>F<d>C</d></d>B",
    ),
    (
        "quotation",
        "A<blockquote>Q</blockquote>B",
        "A<d style='margin:16px 40px'>Q</d>B",
    ),
    (
        "address",
        "A<address>B</address>",
        "A<d style='font-style:italic'>B</d>",
    ),
    (
        "hidden",
        "<table><tr hidden><td>A</td></tr><tr><td>B</td><td hidden>C</td></tr></table><table hidden><tr><td>D</td></tr></table>",
        "<t><r><c>B</c></r></t>",
    ),
];

#[test]
fn element_defaults() {
    check(&CASES);
}
