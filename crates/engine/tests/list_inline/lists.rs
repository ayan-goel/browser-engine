//! Default markers, legacy attributes and the list properties.
use super::*;

const CASES: [Case; 30] = [
    (
        "bullets",
        "<ul><li>A<li>B</ul>",
        "<l><d><m1>•</m1>A</d><d><m1>•</m1>B</d></l>",
    ),
    (
        "bullets by depth",
        "<ul><li>A<ul><li>B<ul><li>C<ul><li>D</ul></ul></ul></ul>",
        "<l><d><m1>•</m1>A<n><d><m1>◦</m1>B<n><d><m1>▪</m1>C<n><d><m1>▪</m1>D</d></n></d></n></d></n></d></l>",
    ),
    (
        "an ordered list counts as depth",
        "<ol><li>A<ul><li>B</ul></ol>",
        "<l><d><m2>1.</m2>A<n><d><m1>◦</m1>B</d></n></d></l>",
    ),
    (
        "directory and menu",
        "<menu><li>A</menu><dir><li>B</dir>",
        "<l><d><m1>•</m1>A</d></l><l><d><m1>•</m1>B</d></l>",
    ),
    (
        "numbers",
        "<ol><li>A<li>B<ol><li>C</ol><li>D</ol>",
        "<l><d><m2>1.</m2>A</d><d><m2>2.</m2>B<n><d><m2>1.</m2>C</d></n></d><d><m2>3.</m2>D</d></l>",
    ),
    (
        "start and value",
        "<ol start=8><li>A<li value=11>B<li>C<li value=x>D</ol>",
        "<l><d><m2>8.</m2>A</d><d><m3>11.</m3>B</d><d><m3>12.</m3>C</d><d><m3>13.</m3>D</d></l>",
    ),
    (
        "reversed",
        "<ol reversed><li>A<li>B<ul><li>x</ul><li hidden>h<li>C</ol>",
        "<l><d><m2>3.</m2>A</d><d><m2>2.</m2>B<n><d><m1>◦</m1>x</d></n></d><d><m2>1.</m2>C</d></l>",
    ),
    (
        "reversed past zero",
        "<ol reversed start=1><li>A<li>B<li>C</ol>",
        "<l><d><m2>1.</m2>A</d><d><m2>0.</m2>B</d><d><m3>-1.</m3>C</d></l>",
    ),
    (
        "reversed with a value",
        "<ol reversed><li value=5>A<li>B</ol>",
        "<l><d><m2>5.</m2>A</d><d><m2>4.</m2>B</d></l>",
    ),
    (
        "letters by attribute",
        "<ol type=a start=26><li>A<li>B</ol><ol type=A><li>C</ol>",
        "<l><d><m2>z.</m2>A</d><d><m3>aa.</m3>B</d></l><l><d><m2>A.</m2>C</d></l>",
    ),
    (
        "numerals by attribute",
        "<ol type=i start=9><li>A<li>B</ol><ol type=I start=2><li>C</ol>",
        "<l><d><m3>ix.</m3>A</d><d><m2>x.</m2>B</d></l><l><d><m3>II.</m3>C</d></l>",
    ),
    (
        "bullets by attribute",
        "<ul type=SQUARE><li>A<li type=circle>B<li type=none>C</ul>",
        "<l><d><m1>▪</m1>A</d><d><m1>◦</m1>B</d><d>C</d></l>",
    ),
    (
        "an attribute of the wrong kind does nothing",
        "<ul type=1><li>A</ul><ol type=disc><li>B<li type=a>C</ol>",
        "<l><d><m1>•</m1>A</d></l><l><d><m2>1.</m2>B</d><d><m2>b.</m2>C</d></l>",
    ),
    (
        "a rule beats the attribute and revert drops it",
        "<ol type=a style='list-style-type:upper-roman'><li>A</ol><ol type=a style='list-style-type:revert'><li>B</ol>",
        "<l><d><m2>I.</m2>A</d></l><l><d><m2>1.</m2>B</d></l>",
    ),
    (
        "letters outside their range",
        "<ol style='list-style-type:lower-alpha' start=0><li>A<li>B</ol>",
        "<l><d><m2>0.</m2>A</d><d><m2>a.</m2>B</d></l>",
    ),
    (
        "latin names",
        "<ol style='list-style-type:lower-latin'><li>A<li style='list-style-type:Upper-Latin'>B</ol>",
        "<l><d><m2>a.</m2>A</d><d><m2>B.</m2>B</d></l>",
    ),
    (
        "lower roman",
        "<ol style='list-style-type:lower-roman' start=4><li>A</ol>",
        "<l><d><m3>iv.</m3>A</d></l>",
    ),
    (
        "none",
        "<ul style='list-style:none;padding:0;margin:0'><li>A<li>B</ul>",
        "<d>A</d><d>B</d>",
    ),
    (
        "inside",
        "<ul style='list-style-position:inside'><li>\n A B<li>C</ul>",
        "<l><d><x id=a style='white-space:pre'>• </x>A B</d><d><x id=b style='white-space:pre'>• </x>C</d></l>",
    ),
    (
        "inside wraps below the marker",
        "<ol style='list-style:inside'><li>abcdefg hij</ol>",
        "<l><d><x id=a style='white-space:pre'>• </x>abcdefg hij</d></l>",
    ),
    (
        "inside before a block",
        "<ul style='list-style-position:inside'><li><div>A</div></ul>",
        "<l><d><x id=a style='white-space:pre'>• </x></d><d>A</d></l>",
    ),
    (
        "shorthand",
        "<ul style='list-style:upper-alpha inside'><li>A</ul><ul style='list-style:none square'><li>B</ul>",
        "<l><d><x id=a style='white-space:pre'>A. </x>A</d></l><l><d><m1>▪</m1>B</d></l>",
    ),
    (
        "shorthand resets the position",
        "<ul style='list-style-position:inside;list-style:circle'><li>A</ul>",
        "<l><d><m1>◦</m1>A</d></l>",
    ),
    (
        "shorthand rejects as a whole",
        "<ul style='list-style:circle;list-style:square url(x);list-style:none none disc;list-style:inside outside'><li>A</ul>",
        "<l><d><m1>◦</m1>A</d></l>",
    ),
    (
        "marker joins the first line of a paragraph",
        "<ul><li><p>A</p><p>B</p></ul>",
        "<l><d><d style='margin:16px 0'><m1>•</m1>A</d><d style='margin:16px 0'>B</d></d></l>",
    ),
    (
        "nested markers share a line",
        "<ul><li><ul><li>A</ul></ul>",
        "<l><n><m1 style='margin-left:-58px;margin-right:48px'>•</m1><m1>◦</m1>A</n></l>",
    ),
    (
        "item type and color of the marker",
        "<ul style='color:red;font-weight:bold'><li><span style='color:blue'>A</span></ul>",
        "<l style='color:red;font-weight:bold'><m1>•</m1><x style='color:blue'>A</x></l>",
    ),
    (
        "marker keeps out of case and lines",
        "<ol type=a style='text-transform:uppercase;text-decoration:underline'><li>b</ol>",
        "<l><m2>a.</m2><x style='text-decoration:underline;text-transform:uppercase'>b</x></l>",
    ),
    (
        "an item in the middle of a tall line",
        "<ul><li>A<span style='line-height:40px'>B</span></ul>",
        "<l><m1>•</m1>A<x style='line-height:40px'>B</x></l>",
    ),
    (
        "display wins over the element",
        "<ul><li style='display:block'>A</ul><ul><div style='display:list-item'>B</div></ul>",
        "<l>A</l><l><m1>•</m1>B</l>",
    ),
];

#[test]
fn authored_lists() {
    check(&CASES, STANDARD);
}
