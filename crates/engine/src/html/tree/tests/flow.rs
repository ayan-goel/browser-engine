//! Omitted end tags, scopes and headings outside tables.
use super::*;

#[test]
fn omitted_end_tags() {
    check(&[
        ("paragraphs", "<p>1<p>2", "<p>1</p><p>2</p>"),
        (
            "blocks end a paragraph",
            "<p>1<div>2</div><p>3<ul><li>4</ul><p>5<hr>6<p>7<section>8",
            "<p>1</p><div>2</div><p>3</p><ul><li>4</li></ul><p>5</p><hr>6<p>7</p><section>8</section>",
        ),
        (
            "a paragraph survives in a line",
            "<p>1<span>2<p>3",
            "<p>1<span>2</span></p><p>3</p>",
        ),
        (
            "items",
            "<ul><li>1<li>2<ol><li>3<li>4</ol>5<li>6</ul>7",
            "<ul><li>1</li><li>2<ol><li>3</li><li>4</li></ol>5</li><li>6</li></ul>7",
        ),
        (
            "an item ends through a div and a paragraph",
            "<ul><li><div><p>1<li>2</ul>",
            "<ul><li><div><p>1</p></div></li><li>2</li></ul>",
        ),
        (
            "an item stays open inside a section",
            "<ul><li><section>1<li>2</ul>",
            "<ul><li><section>1<li>2</li></section></li></ul>",
        ),
        (
            "definitions",
            "<dl><dt>1<dd>2<p>3<dt>4<dt>5<dd>6</dl>7",
            "<dl><dt>1</dt><dd>2<p>3</p></dd><dt>4</dt><dt>5</dt><dd>6</dd></dl>7",
        ),
        (
            "an inner list keeps the outer definition",
            "<dl><dd>1<dl><dt>2<dd>3</dl>4<dt>5</dl>",
            "<dl><dd>1<dl><dt>2</dt><dd>3</dd></dl>4</dd><dt>5</dt></dl>",
        ),
        (
            "options",
            "<select><option>1<option>2<optgroup><option>3<optgroup><option>4</select>5",
            "<select><option>1</option><option>2</option><optgroup><option>3</option></optgroup>\
             <optgroup><option>4</option></optgroup></select>5",
        ),
        (
            "options without a list",
            "<option>1<option>2<optgroup>3",
            "<option>1</option><option>2</option><optgroup>3</optgroup>",
        ),
        (
            "ruby",
            "<ruby>1<rp>(<rt>2<rp>)</ruby>3",
            "<ruby>1<rp>(</rp><rt>2</rt><rp>)</rp></ruby>3",
        ),
        (
            "an outer end tag closes everything inside",
            "<div><ul><li><p>1</div>2",
            "<div><ul><li><p>1</p></li></ul></div>2",
        ),
    ]);
}

#[test]
fn scopes_and_stray_tags() {
    check(&[
        (
            "stray end tags",
            "1</div></li></h2></b></table></td></bogus>2",
            "12",
        ),
        ("an end tag alone makes a paragraph", "1</p>2", "1<p></p>2"),
        ("a break written as an end tag", "1</br>2", "1<br>2"),
        (
            "a button hides the paragraph around it",
            "<p>1<button>2<p>3</button>4",
            "<p>1<button>2<p>3</p></button>4</p>",
        ),
        (
            "buttons never nest",
            "<button>1<button>2",
            "<button>1</button><button>2</button>",
        ),
        (
            "an object hides the outer block",
            "<div>1<object>2</div>3</object>4</div>5",
            "<div>1<object>23</object>4</div>5",
        ),
        (
            "an item end tag stops at an inner list",
            "<ul><li>1<ul></li>2</ul>3</ul>",
            "<ul><li>1<ul>2</ul>3</li></ul>",
        ),
        (
            "an unknown end tag stops at a block",
            "<x-a>1<div>2</x-a>3</div>4</x-a>5",
            "<x-a>1<div>23</div>4</x-a>5",
        ),
        (
            "an unknown end tag closes unknown elements",
            "<x-a>1<x-b>2</x-a>3",
            "<x-a>1<x-b>2</x-b></x-a>3",
        ),
        (
            "one list box at a time",
            "<select><option>1<select>2<input>",
            "<select><option>1</option></select>2<input>",
        ),
        (
            "a form ends around an open block",
            "<form><div>1</form>2</div>3<form>4",
            "<form><div>12</div></form>3<form>4</form>",
        ),
        (
            "forms never nest",
            "<form>1<form>2</form>3",
            "<form>12</form>3",
        ),
        (
            "table parts outside a table",
            "<tr><td>1</td></tr><caption>2<col>3",
            "123",
        ),
        ("frames are skipped", "1<frame>2<frameset>3", "123"),
        ("the older image name", "<image src=a>1", "<img src=a>1"),
    ]);
}

#[test]
fn headings() {
    check(&[
        (
            "a heading ends a heading",
            "<h1>1<h2>2",
            "<h1>1</h1><h2>2</h2>",
        ),
        ("any end tag closes it", "<h1>1</h3>2", "<h1>1</h1>2"),
        (
            "a block inside keeps the heading open",
            "<h1><div>1<h2>2</h1>3</div>4",
            "<h1><div>1<h2>2</h2>3</div>4</h1>",
        ),
        (
            "a paragraph ends first",
            "<p>1<h1>2</p>3",
            "<p>1</p><h1>2<p></p>3</h1>",
        ),
    ]);
}
