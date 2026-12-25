//! Omitted table parts and content moved out of a table.
use super::*;

const CASES: [Case; 18] = [
    (
        "cells",
        "<table><tr><td>A<td>B<tr><th>C<td>D</table>E",
        "<table><tbody><tr><td>A</td><td>B</td></tr><tr><th>C</th><td>D</td></tr></tbody></table>E",
    ),
    (
        "no row",
        "<table><td>A<td>B</table>",
        "<table><tbody><tr><td>A</td><td>B</td></tr></tbody></table>",
    ),
    (
        "child selectors see the group",
        "<style>table > tr > td{background:red}table > tbody > tr > td{background:lime}</style>\
         <table><tr><td>A</table>",
        "<table><tbody><tr><td style='background:lime'>A</td></tr></tbody></table>",
    ),
    (
        "groups",
        "<table><tfoot><td>F<tbody><td>B<thead><th>H</table>",
        "<table><thead><tr><th>H</th></tr></thead><tbody><tr><td>B</td></tr></tbody>\
         <tfoot><tr><td>F</td></tr></tfoot></table>",
    ),
    (
        "caption",
        "<table><caption>C C<tr><td>AAAA</table>",
        "<table><caption>C C</caption><tbody><tr><td>AAAA</td></tr></tbody></table>",
    ),
    (
        "columns",
        "<table><col width=50><col style='background:lime'><tr><td>A<td>B</table>",
        "<table><colgroup><col width=50><col style='background:lime'></colgroup>\
         <tbody><tr><td>A</td><td>B</td></tr></tbody></table>",
    ),
    (
        "spans",
        "<table><tr><td rowspan=2>A<td>B<td>C<tr><td colspan=2>D</table>",
        "<table><tbody><tr><td rowspan=2>A</td><td>B</td><td>C</td></tr>\
         <tr><td colspan=2>D</td></tr></tbody></table>",
    ),
    (
        "blocks in cells",
        "<table><tr><td><ul><li>A<li>B<td><p>C<p>D</table>",
        "<table><tbody><tr><td><ul><li>A</li><li>B</li></ul></td><td><p>C</p><p>D</p></td></tr></tbody></table>",
    ),
    (
        "nested",
        "<table><tr><td>A<table><tr><td>B<td>C</table>D<td>E</table>F",
        "<table><tbody><tr><td>A<table><tbody><tr><td>B</td><td>C</td></tr></tbody></table>D</td>\
         <td>E</td></tr></tbody></table>F",
    ),
    (
        "a cell keeps outer bold out of its rows",
        "<table><tr><td><b>A<td>B</b>C</table>D",
        "<table><tbody><tr><td><b>A</b></td><td>BC</td></tr></tbody></table>D",
    ),
    (
        "end tags out of order",
        "<table><tr><td>A</tr></td><tr><td>B</tbody></table>C",
        "<table><tbody><tr><td>A</td></tr><tr><td>B</td></tr></tbody></table>C",
    ),
    (
        "a table never closed",
        "<table><tr><td>A<table><tr><td>B",
        "<table><tbody><tr><td>A<table><tbody><tr><td>B</td></tr></tbody></table></td></tr></tbody></table>",
    ),
    (
        "text in front",
        "<table>A<tr>B<td>C</td>D</table>E",
        "ABD<table><tbody><tr><td>C</td></tr></tbody></table>E",
    ),
    (
        "a block in front",
        "<table><tr><div>A</div><td>B</table>",
        "<div>A</div><table><tbody><tr><td>B</td></tr></tbody></table>",
    ),
    (
        "in front of an inner table",
        "<table><tr><td>A<table><tr><p>B<td>C</table></table>",
        "<table><tbody><tr><td>A<p>B</p><table><tbody><tr><td>C</td></tr></tbody></table></td></tr></tbody></table>",
    ),
    (
        "bold left open in a table",
        "<table><b>A<tr><td>B</td></tr></table>C",
        "<b>A</b><table><tbody><tr><td>B</td></tr></tbody></table><b>C</b>",
    ),
    (
        "a form around rows",
        "<table><form><tr><td>A<td>B</tr></form></table>C",
        "<table><tbody><tr><td>A</td><td>B</td></tr></tbody></table>C",
    ),
    (
        "legacy attributes",
        "<table border=1 cellpadding=4 bgcolor=aqua><tr valign=top><td>A<br>B<td>C<tr><td align=right>D</table>",
        "<table border=1 cellpadding=4 bgcolor=aqua><tbody><tr valign=top><td>A<br>B</td><td>C</td></tr>\
         <tr><td align=right>D</td></tr></tbody></table>",
    ),
];

#[test]
fn table_pairs() {
    check(&CASES);
}
