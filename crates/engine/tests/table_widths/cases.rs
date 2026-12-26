//! Name, body, then the first word of each cell and its left edge. Chrome
//! placed every one within one pixel of it on 2026-12-26.
use super::Case;

pub const CASES: [Case; 35] = [
    (
        "content only",
        "<table style=''><tr><td>a<td>b</table>",
        &[("a", 0.), ("b", 7.1)],
    ),
    (
        "full width follows content",
        "<table style='width:100%'><tr><td>a<td>bb<td>c</table>",
        &[("a", 0.), ("bb", 141.08), ("c", 458.92)],
    ),
    (
        "surplus skips a fixed column",
        "<table style='width:100%'><tr><td style='width:100px'>a<td>b<td>c</table>",
        &[("a", 0.), ("b", 100.), ("c", 364.87)],
    ),
    (
        "two fixed columns share surplus",
        "<table style='width:600px'><tr><td style='width:100px'>a<td style='width:200px'>b<td style='width:0'>c</table>",
        &[("a", 0.), ("b", 195.38), ("c", 586.13)],
    ),
    (
        "only fixed columns",
        "<table style='width:600px'><tr><td style='width:100px'>a<td style='width:200px'>b</table>",
        &[("a", 0.), ("b", 200.)],
    ),
    (
        "percentages of a full table",
        "<table style='width:100%'><tr><td style='width:30%'>a<td style='width:20%'>b<td>c</table>",
        &[("a", 0.), ("b", 180.), ("c", 300.)],
    ),
    (
        "percentages past 100",
        "<table style='width:100%'><tr><td style='width:70%'>a<td style='width:70%'>b<td>c</table>",
        &[("a", 0.), ("b", 414.99), ("c", 592.9)],
    ),
    (
        "percentages short of 100",
        "<table style='width:100%'><tr><td style='width:30%'>a<td style='width:30%'>b</table>",
        &[("a", 0.), ("b", 300.)],
    ),
    (
        "percentage beside fixed",
        "<table style='width:100%'><tr><td style='width:50%'>a<td style='width:100px'>b<td>c</table>",
        &[("a", 0.), ("b", 300.), ("c", 400.)],
    ),
    (
        "percentage widens an automatic table",
        "<table style=''><tr><td style='width:25%'>a word here<td>b</table>",
        &[("a", 0.), ("b", 75.52)],
    ),
    (
        "full percentage column",
        "<table style=''><tr><td>a<td style='width:100%'>b</table>",
        &[("a", 0.), ("b", 7.1)],
    ),
    (
        "fixed widths shrink to words",
        "<table style='width:150px'><tr><td style='width:200px'>a<td style='width:100px'>b</table>",
        &[("a", 0.), ("b", 98.44)],
    ),
    (
        "wide fixed columns in the page",
        "<table style=''><tr><td style='width:500px'>a<td style='width:400px'>b</table>",
        &[("a", 0.), ("b", 332.9)],
    ),
    (
        "long text yields to fixed",
        "<table style=''><tr><td>a quite a long piece of text that would like much more room than it gets here in one line<td style='width:200px'>b</table>",
        &[("a", 0.), ("b", 400.)],
    ),
    (
        "two long texts",
        "<table style=''><tr><td>a quite a long piece of text that would like much more room than it gets here in one line<td>b quite a long piece of text that would like much more room than it gets here in one line quite a long piece of text that would like much more room than it gets here in one line</table>",
        &[("a", 0.), ("b", 209.67)],
    ),
    (
        "fixed cell limits long text below",
        "<table style=''><tr><td style='width:100px'>a<td>b<tr><td>c quite a long piece of text that would like much more room than it gets here in one line<td>d</table>",
        &[("a", 0.), ("b", 100.), ("c", 0.), ("d", 100.)],
    ),
    (
        "widest of two fixed cells",
        "<table style=''><tr><td style='width:100px'>a<td>b<tr><td style='width:140px'>c<td>d</table>",
        &[("a", 0.), ("b", 140.), ("c", 0.), ("d", 140.)],
    ),
    (
        "percentage and fixed in one column",
        "<table style='width:400px'><tr><td style='width:100px'>a<td>b<tr><td style='width:50%'>c<td>d</table>",
        &[("a", 0.), ("b", 200.), ("c", 0.), ("d", 200.)],
    ),
    (
        "minimum width of a cell",
        "<table style=''><tr><td style='min-width:120px'>a<td>b</table>",
        &[("a", 0.), ("b", 120.)],
    ),
    (
        "maximum width of a cell",
        "<table style=''><tr><td style='max-width:90px'>a quite a long piece of text that would like much more room than it gets here in one line<td>b</table>",
        &[("a", 0.), ("b", 90.)],
    ),
    (
        "heading over two columns",
        "<table style=''><tr><td colspan=2>heading<td>x<tr><td>a<td>bbb<td>c</table>",
        &[
            ("heading", 0.),
            ("x", 50.65),
            ("a", 0.),
            ("bbb", 11.56),
            ("c", 50.65),
        ],
    ),
    (
        "wide heading follows content",
        "<table style=''><tr><td colspan=2>a very wide heading here<td>x<tr><td>a<td>bbb<td>c</table>",
        &[
            ("a", 0.),
            ("x", 160.81),
            ("a", 0.),
            ("bbb", 36.72),
            ("c", 160.81),
        ],
    ),
    (
        "heading with a width",
        "<table style=''><tr><td colspan=2 style='width:300px'>h<td>x<tr><td>a<td>b<td>c</table>",
        &[
            ("h", 0.),
            ("x", 300.),
            ("a", 0.),
            ("b", 141.08),
            ("c", 300.),
        ],
    ),
    (
        "heading with a percentage",
        "<table style='width:100%'><tr><td colspan=2 style='width:60%'>h<td>x<tr><td>a<td>b<td>c</table>",
        &[
            ("h", 0.),
            ("x", 360.),
            ("a", 0.),
            ("b", 169.29),
            ("c", 360.),
        ],
    ),
    (
        "heading beside a fixed column",
        "<table style=''><tr><td colspan=2 style='width:300px'>h<tr><td style='width:50px'>a<td>b</table>",
        &[("h", 0.), ("a", 0.), ("b", 50.)],
    ),
    (
        "span without other cells",
        "<table style='width:100%'><tr><td colspan=2 style='width:20px'>a<td style='width:20px'>b</table>",
        &[("a", 0.), ("b", 580.)],
    ),
    (
        "column elements",
        "<table style='width:100%'><col style='width:50px'><col style='width:40%'><col><tr><td>a<td>b<td>c</table>",
        &[("a", 0.), ("b", 50.), ("c", 290.)],
    ),
    (
        "group width per column",
        "<table><colgroup style='width:80px'><col><col style='width:30px'></colgroup><tr><td>a<td>b<td>c</table>",
        &[("a", 0.), ("b", 80.), ("c", 110.)],
    ),
    (
        "attributes",
        "<table width=100%><tr><td width=120>a<td width=25%>b<td>c</table>",
        &[("a", 0.), ("b", 120.), ("c", 270.)],
    ),
    (
        "spacing counts",
        "<table style='width:100%;border-spacing:10px'><tr><td style='width:50%'>a<td>b</table>",
        &[("a", 10.), ("b", 305.)],
    ),
    (
        "padding counts",
        "<style>td{padding:0 10px}</style><table style='width:300px'><tr><td style='width:100px'>a<td>b</table>",
        &[("a", 10.), ("b", 130.)],
    ),
    (
        "border box cells",
        "<style>td{padding:0 10px;box-sizing:border-box}</style><table style='width:300px'><tr><td style='width:100px'>a<td>b</table>",
        &[("a", 10.), ("b", 110.)],
    ),
    (
        "nested full table",
        "<table style='width:100%'><tr><td style='width:50%'><table style='width:100%'><tr><td style='width:50%'>a<td>b</table><td>c</table>",
        &[("a", 0.), ("b", 150.), ("c", 300.)],
    ),
    (
        "empty flexible column",
        "<table style='width:100%'><tr><td style='width:100px'>a<td><td style='width:50px'>c</table>",
        &[("a", 0.), ("c", 550.)],
    ),
    (
        "narrow page",
        "<div style='width:90px'><table style='width:100%'><tr><td style='width:50%'>a word<td>another word</table></div>",
        &[("a", 0.), ("another", 42.02)],
    ),
];
