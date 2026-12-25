//! Omitted table parts and content that a table cannot hold.
use super::*;

#[test]
fn omitted_parts() {
    check(&[
        (
            "cells and rows",
            "<table><tr><td>1<td>2<tr><th>3<td>4</table>5",
            "<table><tbody><tr><td>1</td><td>2</td></tr><tr><th>3</th><td>4</td></tr></tbody></table>5",
        ),
        (
            "a cell alone",
            "<table><td>1",
            "<table><tbody><tr><td>1</td></tr></tbody></table>",
        ),
        (
            "groups",
            "<table><thead><tr><th>1<tfoot><td>2<tbody><tr><td>3<tbody><td>4</table>",
            "<table><thead><tr><th>1</th></tr></thead><tfoot><tr><td>2</td></tr></tfoot>\
             <tbody><tr><td>3</td></tr></tbody><tbody><tr><td>4</td></tr></tbody></table>",
        ),
        (
            "caption and columns",
            "<table><caption><p>1<col><col><colgroup><col><tr><td>2</table>",
            "<table><caption><p>1</p></caption><colgroup><col><col></colgroup>\
             <colgroup><col></colgroup><tbody><tr><td>2</td></tr></tbody></table>",
        ),
        (
            "end tags out of order",
            "<table><tr><td>1</tr></td><tr><td>2</tbody></tr><td>3</table>",
            "<table><tbody><tr><td>1</td></tr><tr><td>2</td></tr></tbody>\
             <tbody><tr><td>3</td></tr></tbody></table>",
        ),
        (
            "blocks inside a cell",
            "<table><tr><td><div><p>1<td><ul><li>2</table>3",
            "<table><tbody><tr><td><div><p>1</p></div></td><td><ul><li>2</li></ul></td></tr></tbody></table>3",
        ),
        (
            "a nested table",
            "<table><td>1<table><td>2<td>3</table>4<td>5</table>6",
            "<table><tbody><tr><td>1<table><tbody><tr><td>2</td><td>3</td></tr></tbody></table>4</td>\
             <td>5</td></tr></tbody></table>6",
        ),
        (
            "a table directly in a table",
            "<table><tr><table><td>1</table>2",
            "<table><tbody><tr></tr></tbody></table><table><tbody><tr><td>1</td></tr></tbody></table>2",
        ),
        (
            "spaces between parts",
            "<table> <tr> <td> 1 </td> </tr> </table>",
            "<table> <tbody><tr> <td> 1 </td> </tr> </tbody></table>",
        ),
        (
            "a paragraph ends first",
            "<p>1<table><td>2",
            "<p>1</p><table><tbody><tr><td>2</td></tr></tbody></table>",
        ),
        (
            "end tags from outside",
            "<div><table><tr><td>1</div>2</body>3</table>4</div>5",
            "<div><table><tbody><tr><td>123</td></tr></tbody></table>4</div>5",
        ),
    ]);
}

#[test]
fn misplaced_content_moves_ahead() {
    check(&[
        (
            "text joins across rows",
            "0<table>1<tr>2<td>3</td>4</table>5",
            "0124<table><tbody><tr><td>3</td></tr></tbody></table>5",
        ),
        (
            "blocks",
            "<table><div>1<p>2<tr><td>3</table>4",
            "<div>1<p>2</p></div><table><tbody><tr><td>3</td></tr></tbody></table>4",
        ),
        (
            "a stray paragraph end",
            "<table></p><tr><td>1</table>",
            "<p></p><table><tbody><tr><td>1</td></tr></tbody></table>",
        ),
        (
            "inside an outer cell",
            "<table><td>1<table>2<td>3</table></table>",
            "<table><tbody><tr><td>12<table><tbody><tr><td>3</td></tr></tbody></table></td></tr></tbody></table>",
        ),
        (
            "fields",
            "<table><input type=Hidden name=a><input name=b><tr><td>1</table>",
            "<input name=b><table><input name=a type=Hidden><tbody><tr><td>1</td></tr></tbody></table>",
        ),
        (
            "text after columns",
            "<table><col> 1<td>2</table>",
            "1<table><colgroup><col> </colgroup><tbody><tr><td>2</td></tr></tbody></table>",
        ),
        (
            "metadata stays",
            "<table><style>a</style><script>b</script><tr><td>1</table>",
            "<table><style>a</style><script>b</script><tbody><tr><td>1</td></tr></tbody></table>",
        ),
    ]);
    // A form stays empty inside a table, so reading the result again ends it
    // at once and a second form may start. Compare it only once.
    assert_eq!(
        whole("<table><form><tr><td><form>1<input></form></table><form>2"),
        "<html><head></head><body><table><form></form><tbody><tr><td>1<input></td></tr></tbody></table>\
         <form>2</form></body></html>"
    );
}
