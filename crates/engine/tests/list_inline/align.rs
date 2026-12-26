//! `center` and `align` against automatic margins and text-align.
use super::*;

const CASES: [Case; 17] = [
    (
        "center moves a box",
        "<center><div style='width:60px;background:lime'>A</div></center>",
        "<d style='width:60px;margin:0 auto;background:lime;text-align:center'>A</d>",
    ),
    (
        "center moves a table and leaves its text",
        "<center><table style='width:80px;background:lime'><tr><td>A</table></center>",
        "<table style='width:80px;margin:0 auto;background:lime'><tr><td>A</table>",
    ),
    (
        "nested boxes",
        "<center><div style='width:100px;background:lime'><div style='width:40px;background:red'>A</div></div></center>",
        "<d style='width:100px;margin:0 auto;background:lime;text-align:center'>\
         <d style='width:40px;margin:0 auto;background:red'>A</d></d>",
    ),
    (
        "own margins stay",
        "<center><div style='width:60px;margin:0 30px 0 10px;background:lime'>A</div></center>",
        "<d style='padding:0 30px 0 10px'><d style='width:60px;margin:0 auto;background:lime;text-align:center'>A</d></d>",
    ),
    (
        "an automatic margin wins",
        "<center><div style='width:60px;margin-left:auto;background:lime'>A</div></center>",
        "<d style='width:60px;margin-left:auto;background:lime;text-align:center'>A</d>",
    ),
    (
        "division right",
        "<div align=RIGHT>B<div style='width:60px;background:lime'>A</div></div>",
        "<d style='text-align:right'>B<d style='width:60px;margin-left:auto;background:lime'>A</d></d>",
    ),
    (
        "division middle",
        "<div align=middle><div style='width:60px;background:lime'>A</div></div>",
        "<d style='width:60px;margin:0 auto;background:lime;text-align:center'>A</d>",
    ),
    (
        "division left inside center",
        "<center><div align=left>B<div style='width:60px;background:lime'>A</div></div></center>",
        "B<d style='width:60px;background:lime'>A</d>",
    ),
    (
        "an author alignment moves only text",
        "<center><div style='text-align:center'><div style='width:60px;background:lime'>A</div></div></center>",
        "<d style='text-align:center'><d style='width:60px;background:lime'>A</d></d>",
    ),
    (
        "paragraph and heading",
        "<p align=center style='margin:0'>A</p><h2 align=right style='margin:0;font-size:16px'>B</h2>",
        "<d style='text-align:center'>A</d><d style='text-align:right;font-weight:bold'>B</d>",
    ),
    (
        "a paragraph moves no box",
        "<p align=center style='margin:0'><span style='display:block;width:60px;background:lime'>A</span></p>",
        "<d style='text-align:center'><d style='width:60px;background:lime'>A</d></d>",
    ),
    (
        "unknown values",
        "<div align=middling>A</div><p align=middle style='margin:0'>B</p><span align=right>C</span>",
        "<d>A</d><d>B</d>C",
    ),
    (
        "a cell moves its boxes",
        "<table style='width:120px'><tr><td align=center><div style='width:40px;background:lime'>A</div></table>",
        "<table style='width:120px'><tr><td style='text-align:center'><div style='width:40px;margin:0 auto;background:lime'>A</div></table>",
    ),
    (
        "a row moves the boxes of its cells",
        "<table style='width:120px'><tr align=right><td><div style='width:40px;background:lime'>A</div></table>",
        "<table style='width:120px'><tr><td style='text-align:right'><div style='width:40px;margin-left:auto;background:lime'>A</div></table>",
    ),
    (
        "center moves a block picture box",
        "<center><svg style='display:block;width:40px;height:10px;background:lime'></svg></center>",
        "<d style='width:40px;height:10px;margin:0 auto;background:lime'></d>",
    ),
    (
        "picture side",
        "<img align=left alt=X style='background:lime'>AB<br>C",
        "<x style='float:left;background:lime'>X</x>AB<br>C",
    ),
    (
        "cell without breaks",
        "<table style='width:20px'><tr><td nowrap>A B C D<td>E F</table>",
        "<table style='width:20px'><tr><td style='white-space:nowrap'>A B C D<td>E F</table>",
    ),
];

#[test]
fn authored_alignment() {
    check(&CASES, STANDARD);
}
