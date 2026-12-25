//! Legacy attributes and their place below every author rule.
use super::*;

const CASES: [Case; 32] = [
    (
        "cellpadding",
        "<table cellpadding=6><tr><td>A</td><th>B</th></tr></table>",
        "<t><r><c style='padding:6px'>A</c><h style='padding:6px'>B</h></r></t>",
    ),
    (
        "cellpadding through a group",
        "<table cellpadding=' +6px'><tbody><tr><td>A</td></tr></tbody></table>",
        "<t><r><c style='padding:6px'>A</c></r></t>",
    ),
    (
        "cellpadding stops at a nested table",
        "<table cellpadding=6><tr><td><table><tr><td>A</td></tr></table></td></tr></table>",
        "<t><r><c style='padding:6px'><t><r><c>A</c></r></t></c></r></t>",
    ),
    (
        "cellpadding zero",
        "<table cellpadding=0><tr><td>A</td></tr></table>",
        "<t><r><c style='padding:0'>A</c></r></t>",
    ),
    (
        "cellpadding under author padding",
        "<style>td{padding-left:9px}</style><table cellpadding=6><tr><td>A</td></tr></table>",
        "<t><r><c style='padding:6px 6px 6px 9px'>A</c></r></t>",
    ),
    (
        "cellspacing",
        "<table cellspacing=7 style='background:lime'><tr><td>A</td><td>B</td></tr></table>",
        "<t style='border-spacing:7px;background:lime'><r><c>A</c><c>B</c></r></t>",
    ),
    (
        "cellspacing zero",
        "<table cellspacing=0><tr><td>A</td><td>B</td></tr></table>",
        "<t style='border-spacing:0'><r><c>A</c><c>B</c></r></t>",
    ),
    (
        "cellspacing under an author rule",
        "<style>table{border-spacing:3px}</style><table cellspacing=7><tr><td>A</td><td>B</td></tr></table>",
        "<t style='border-spacing:3px'><r><c>A</c><c>B</c></r></t>",
    ),
    (
        "rejected numbers",
        "<table cellspacing=-1 cellpadding=x><tr><td>A</td></tr></table>",
        "<t><r><c>A</c></r></t>",
    ),
    (
        "border",
        "<table border=3><tr><td>A</td></tr></table>",
        "<t style='border:3px solid gray'><r><c style='border:1px solid gray'>A</c></r></t>",
    ),
    (
        "border without a number",
        "<table border><tr><td>A</td></tr></table>",
        "<t style='border:1px solid gray'><r><c style='border:1px solid gray'>A</c></r></t>",
    ),
    (
        "border zero",
        "<table border=0><tr><td>A</td></tr></table>",
        "<t><r><c>A</c></r></t>",
    ),
    (
        "border under author rules",
        "<style>table{border:0}td{border-color:red}</style><table border=3><tr><td>A</td></tr></table>",
        "<t><r><c style='border:1px solid red'>A</c></r></t>",
    ),
    (
        "border collapses",
        "<table border=3 style='border-collapse:collapse'><tr><td>A</td><td>B</td></tr></table>",
        "<t style='border:3px solid gray;border-collapse:collapse'>\
         <r><c style='border:1px solid gray'>A</c><c style='border:1px solid gray'>B</c></r></t>",
    ),
    (
        "widths",
        "<table width=120><tr><td width=80>A</td><td>B</td></tr></table>",
        "<t style='width:120px'><r><c style='width:80px'>A</c><c>B</c></r></t>",
    ),
    (
        "percentage width",
        "<table width='50%' bgcolor=lime><tr><td>A</td></tr></table>",
        "<t style='width:50%;background:lime'><r><c>A</c></r></t>",
    ),
    (
        "fractional width",
        "<table width='90.5 px' bgcolor=lime><tr><td>A</td></tr></table>",
        "<t style='width:90.5px;background:lime'><r><c>A</c></r></t>",
    ),
    (
        "ignored widths",
        "<table width=0><tr><td width=-4>A</td><td width=auto>B</td></tr></table>",
        "<t><r><c>A</c><c>B</c></r></t>",
    ),
    (
        "width under an author rule",
        "<style>table{width:auto}</style><table width=120 bgcolor=lime><tr><td>A</td></tr></table>",
        "<t style='background:lime'><r><c>A</c></r></t>",
    ),
    (
        "column widths",
        "<table><colgroup width=60></colgroup><col width=40><tr><td>A</td><td>B</td><td>C</td></tr></table>",
        "<t><q style='width:60px'></q><k style='width:40px'></k><r><c>A</c><c>B</c><c>C</c></r></t>",
    ),
    (
        "heights",
        "<table height=100 bgcolor=aqua><tr height=30><td>A</td></tr><tr><td height=40>B</td></tr></table>",
        "<t style='height:100px;background:aqua'><r style='height:30px'><c>A</c></r><r><c style='height:40px'>B</c></r></t>",
    ),
    (
        "align on a cell",
        "<table><tr><td>wide text</td></tr><tr><td align=RIGHT>A</td></tr></table>",
        "<t><r><c>wide text</c></r><r><c style='text-align:right'>A</c></r></t>",
    ),
    (
        "align on a row",
        "<table><tr><td>wide text</td></tr><tr align=right><td>A</td></tr><tr align=right><th>B</th></tr></table>",
        "<t><r><c>wide text</c></r><r><c style='text-align:right'>A</c></r><r><h style='text-align:right'>B</h></r></t>",
    ),
    (
        "align left on a heading",
        "<table><tr><td>wide text</td></tr><tr><th align=left>B</th></tr></table>",
        "<t><r><c>wide text</c></r><r><h style='text-align:left'>B</h></r></t>",
    ),
    (
        "centered table",
        "<table align=center><tr><td>A</td></tr></table>",
        "<t style='margin:0 auto'><r><c>A</c></r></t>",
    ),
    (
        "floating table",
        "<table align=right><tr><td>A</td></tr></table>B",
        "<t style='float:right'><r><c>A</c></r></t>B",
    ),
    (
        "valign",
        "<table><tr><td><div style='height:60px'>A</div></td><td valign=top>B</td><td valign=Bottom>C</td><td valign=baseline>D</td></tr></table>",
        "<t><r><c><div style='height:60px'>A</div></c><c style='vertical-align:top'>B</c>\
         <c style='vertical-align:bottom'>C</c><c style='vertical-align:baseline'>D</c></r></t>",
    ),
    (
        "valign on rows and groups",
        "<table><tr valign=top><td><div style='height:60px'>A</div></td><td>B</td></tr>\
         <tbody valign=bottom><tr><td><div style='height:60px'>C</div></td><td>D</td></tr></tbody></table>",
        "<t><r><c><div style='height:60px'>A</div></c><c style='vertical-align:top'>B</c></r>\
         <r><c><div style='height:60px'>C</div></c><c style='vertical-align:bottom'>D</c></r></t>",
    ),
    (
        "valign under an author rule",
        "<style>td{vertical-align:bottom}</style><table><tr><td><div style='height:60px'>A</div></td><td valign=top>B</td></tr></table>",
        "<t><r><c><div style='height:60px'>A</div></c><c style='vertical-align:bottom'>B</c></r></t>",
    ),
    (
        "bgcolor",
        "<table bgcolor=#FC0><tr bgcolor='00ff00'><td>A</td><td bgcolor=' red '>B</td></tr></table>",
        "<t style='background:#fc0'><r style='background:#0f0'><c>A</c><c style='background:red'>B</c></r></t>",
    ),
    (
        "bgcolor under an author rule",
        "<style>td{background:none}</style><table><tr><td bgcolor=red>B</td></tr></table>",
        "<t><r><c>B</c></r></t>",
    ),
    (
        "rule attributes",
        "A<hr width=40 align=left>B<hr width='50%' align=right>",
        "A<d style='margin:8px 0;border:1px solid gray;width:40px'></d>B\
         <d style='margin:8px 0 8px auto;border:1px solid gray;width:50%'></d>",
    ),
];

#[test]
fn legacy_attributes() {
    check(&CASES);
}
