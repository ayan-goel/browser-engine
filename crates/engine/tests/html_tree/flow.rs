//! Lists, paragraphs, headings and formatting.
use super::*;

const CASES: [Case; 18] = [
    (
        "items",
        "<ul><li>A<li>B<li>C</ul>D",
        "<ul><li>A</li><li>B</li><li>C</li></ul>D",
    ),
    (
        "nested items",
        "<ul><li>A<ul><li>B<li>C</ul><li>D</ul>",
        "<ul><li>A<ul><li>B</li><li>C</li></ul></li><li>D</li></ul>",
    ),
    (
        "items with blocks",
        "<ol><li><div><p>A<li><p>B</ol>",
        "<ol><li><div><p>A</p></div></li><li><p>B</p></li></ol>",
    ),
    (
        "definitions",
        "<dl><dt>A<dd>B<dt>C<dd><p>D</dl>E",
        "<dl><dt>A</dt><dd>B</dd><dt>C</dt><dd><p>D</p></dd></dl>E",
    ),
    (
        "paragraphs before blocks",
        "<p>A<div>B</div><p>C<ul><li>D</ul><p>E<hr>F",
        "<p>A</p><div>B</div><p>C</p><ul><li>D</li></ul><p>E</p><hr>F",
    ),
    (
        "a stray paragraph end",
        "<p>A<div>B</div></p>C",
        "<p>A</p><div>B</div><p></p>C",
    ),
    ("headings", "<h1>A<h2>B</h1>C", "<h1>A</h1><h2>B</h2>C"),
    (
        "crossed formatting",
        "<b>A<i>B</b>C</i>D",
        "<b>A<i>B</i></b><i>C</i>D",
    ),
    (
        "bold across paragraphs",
        "<p>A<b>B<p>C</b>D<p>E",
        "<p>A<b>B</b></p><p><b>C</b>D</p><p>E</p>",
    ),
    (
        "bold around a block",
        "<b>A<div>B</b>C</div>D",
        "<b>A</b><div><b>B</b>C</div>D",
    ),
    (
        "italics around nested blocks",
        "<i>A<div>B<div>C</i>D</div>E</div>F",
        "<i>A</i><div><i>B</i><div><i>C</i>D</div>E</div>F",
    ),
    (
        "a link around a block",
        "<a href=x>A<div>B</a>C</div>D",
        "<a href=x>A</a><div><a href=x>B</a>C</div>D",
    ),
    (
        "a link never closed",
        "<a href=x>A<a href=y>B</a>C",
        "<a href=x>A</a><a href=y>B</a>C",
    ),
    (
        "small text in items",
        "<ul><li><small>A<li>B</small>C</ul>D",
        "<ul><li><small>A</small></li><li><small>B</small>C</li></ul>D",
    ),
    (
        "stray end tags",
        "<div>A</section></li></b>B</div></div>C",
        "<div>AB</div>C",
    ),
    (
        "content after the end",
        "<div>A</body></html>B<p>C",
        "<div>AB<p>C</p></div>",
    ),
    (
        "a style between head and body",
        "<title>T</title></head><style>p{color:red}</style><body><p>A",
        "<html><head><title>T</title><style>p{color:red}</style></head><body><p>A</p></body></html>",
    ),
    (
        "late attributes",
        "A<body style='background:aqua'><p>B",
        "<html><head></head><body style='background:aqua'>A<p>B</p></body></html>",
    ),
];

#[test]
fn flow_pairs() {
    check(&CASES);
}
