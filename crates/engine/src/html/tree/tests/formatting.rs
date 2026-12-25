//! Misnested formatting and how far it reaches.
use super::*;

#[test]
fn blocks_split_formatting() {
    check(&[
        ("crossed", "<b>1<i>2</b>3</i>4", "<b>1<i>2</i></b><i>3</i>4"),
        (
            "a paragraph",
            "<b>1<p>2</b>3</p>4",
            "<b>1</b><p><b>2</b>3</p>4",
        ),
        (
            "two blocks",
            "<i>1<div>2<div>3</i>4",
            "<i>1</i><div><i>2</i><div><i>3</i>4</div></div>",
        ),
        (
            "formatting between",
            "<a>1<b>2<i>3<div>4</a>5",
            "<a>1<b>2<i>3</i></b></a><b><i><div><a>4</a>5</div></i></b>",
        ),
        (
            "only three copies between",
            "<a><b><i><u><s>1<div>2</a>3",
            "<a><b><i><u><s>1</s></u></i></b></a><i><u><s><div><a>2</a>3</div></s></u></i>",
        ),
        (
            "an ordinary element between",
            "<b><span>1<div>2</b>3",
            "<b><span>1</span></b><div><b>2</b>3</div>",
        ),
        (
            "attributes follow",
            "<font color=red>1<p>2</font>3<p>4",
            "<font color=red>1</font><p><font color=red>2</font>3</p><p>4</p>",
        ),
    ]);
}

#[test]
fn formatting_reopens_until_closed() {
    check(&[
        (
            "paragraphs",
            "<p>1<b>2<p>3</b>4<p>5",
            "<p>1<b>2</b></p><p><b>3</b>4</p><p>5</p>",
        ),
        (
            "nothing but a tag needs it",
            "<p><b>1<p><p>2",
            "<p><b>1</b></p><p></p><p><b>2</b></p>",
        ),
        (
            "three identical ones at most",
            "<p><b><b><b><b>1<p>2",
            "<p><b><b><b><b>1</b></b></b></b></p><p><b><b><b>2</b></b></b></p>",
        ),
        (
            "different attributes count apart",
            "<p><b id=1><b id=2><b id=1><b id=1>1<p>2",
            "<p><b id=1><b id=2><b id=1><b id=1>1</b></b></b></b></p>\
             <p><b id=1><b id=2><b id=1><b id=1>2</b></b></b></b></p>",
        ),
        (
            "a cell keeps it out",
            "<b><table><td>1</b>2<i>3<td>4</table>5</b>6",
            "<b><table><tbody><tr><td>12<i>3</i></td><td>4</td></tr></tbody></table>5</b>6",
        ),
        (
            "unclosed in front of a table",
            "<table><b>1<tr><td>2</td></tr>3</table>4",
            "<b>1</b><b>3</b><table><tbody><tr><td>2</td></tr></tbody></table><b>4</b>",
        ),
        (
            "an object keeps it in",
            "<p><object><b>1</object>2",
            "<p><object><b>1</b></object>2</p>",
        ),
        (
            "one line at a time",
            "<nobr>1<nobr>2",
            "<nobr>1</nobr><nobr>2</nobr>",
        ),
    ]);
}

#[test]
fn links_never_nest() {
    check(&[
        (
            "in a line",
            "<a href=x>1<a href=y>2</a>3",
            "<a href=x>1</a><a href=y>2</a>3",
        ),
        (
            "across a block",
            "<a href=x>1<div>2<a href=y>3",
            "<a href=x>1</a><div><a href=x>2</a><a href=y>3</a></div>",
        ),
        (
            "through paragraphs",
            "<p><a href=x>1<p>2</a>3",
            "<p><a href=x>1</a></p><p><a href=x>2</a>3</p>",
        ),
    ]);
    // The Standard itself notes this indirect nesting, which no markup
    // can state directly. The final text belongs to the second link.
    assert_eq!(
        whole("<a href=x>1<table><a href=y>2</table>3"),
        "<html><head></head><body><a href=x>1<a href=y>2</a><table></table></a><a href=y>3</a></body></html>"
    );
}
