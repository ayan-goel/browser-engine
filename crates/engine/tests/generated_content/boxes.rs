use super::Case;

macro_rules! case {
    ($name:literal, $rules:literal, $before:literal, $after:literal, $body:literal, $texts:expr) => {
        Case {
            name: $name,
            rules: $rules,
            before: $before,
            after: $after,
            body: $body,
            texts: &$texts,
        }
    };
}

pub(super) const CASES: &[Case] = &[
    // Text and inheritance.
    case!(
        "quotes",
        "",
        "content:'\\201C'",
        "content:'\\201D'",
        "<p class=t>{b}Read it{a}</p>",
        ["“", "”"]
    ),
    case!(
        "adjacent strings",
        "",
        "content:'a' \"b\"'c'",
        "",
        "<p class=t>{b}d</p>",
        ["abc"]
    ),
    case!(
        "attribute",
        "",
        "",
        "content:' (' attr(data-Key) attr(none) ')'",
        "<a class=t href=x data-key=k&amp;1>Go{a}</a>",
        [" (k&amp;1)"]
    ),
    case!(
        "font and color",
        ".t{color:red;font-size:20px}",
        "content:'x';color:blue;font-weight:bold;font-size:.5em",
        "content:'y'",
        "<p class=t>{b}m{a}</p>",
        ["x", "y"]
    ),
    case!(
        "wrapping",
        ".t{width:50px}",
        "content:'aa bb cc '",
        "content:' dd'",
        "<p class=t>{b}ee ff{a}</p>",
        ["aa bb cc ", " dd"]
    ),
    case!(
        "unbroken group",
        ".t{width:50px}",
        "",
        "content:'!!'",
        "<p class=t>aaaa bb{a}</p>",
        ["!!"]
    ),
    case!(
        "case and tracking",
        ".t{text-transform:uppercase;letter-spacing:2px}",
        "content:'ab'",
        "content:'cd';text-transform:none",
        "<p class=t>{b}ef{a}</p>",
        ["ab", "cd"]
    ),
    case!(
        "preserved break",
        "",
        "content:'a\\A b';white-space:pre-line",
        "",
        "<p class=t>{b}c</p>",
        ["a\nb"]
    ),
    case!(
        "collapsed spaces",
        "",
        "content:' a  '",
        "content:'  b '",
        "<p class=t>{b} c {a}</p>",
        [" a  ", "  b "]
    ),
    case!(
        "variables",
        ".t{--mark:'>' ;--side:attr(id)}",
        "content:var(--mark)",
        "content:var(--side) var(--none,'.')",
        "<p class=t id=n>{b}x{a}</p>",
        [">", "n."]
    ),
    // Boxes.
    case!(
        "block",
        "",
        "content:'t';display:block;height:30px;background:lime",
        "content:'';display:block;height:4px;background:red",
        "<div class=t>{b}body{a}</div>",
        ["t", ""]
    ),
    case!(
        "inline-block",
        "",
        "",
        "content:'';display:inline-block;width:12px;height:8px;margin-left:4px;background:blue",
        "<a class=t href=x>link{a}</a> more",
        [""]
    ),
    case!(
        "padded inline",
        "",
        "content:'new';padding:0 5px;border:1px solid red;background:yellow",
        "",
        "<p class=t>{b}item</p>",
        ["new"]
    ),
    case!(
        "table",
        "",
        "content:' ';display:table",
        "content:' ';display:table",
        "<div class=t>{b}<p>x</p>{a}</div>y",
        [" ", " "]
    ),
    case!(
        "table clearfix",
        "i{float:left;width:30px;height:50px;background:red}.t{background:lime}",
        "",
        "content:'';display:table;clear:both",
        "<div class=t><i></i>x{a}</div>y",
        [""]
    ),
    case!(
        "block clearfix",
        "i{float:left;width:30px;height:50px;background:red}.t{background:lime}",
        "",
        "content:'';display:block;clear:both",
        "<div class=t><i></i>x{a}</div>y",
        [""]
    ),
    case!(
        "flex items",
        ".t{display:flex;gap:10px;height:30px}",
        "content:'';width:10px;background:red",
        "content:'z';margin-left:auto",
        "<div class=t>{b}<b>m</b>{a}</div>",
        ["", "z"]
    ),
    case!(
        "grid item",
        ".t{display:grid}",
        "content:'top';height:30px;background:lime",
        "",
        "<div class=t>{b}<b>m</b></div>",
        ["top"]
    ),
    case!(
        "explicit grid items",
        ".t{display:grid;grid-template-columns:30px 50px 40px}",
        "content:'a';background:lime",
        "content:'';grid-column:2;height:20px;background:red",
        "<div class=t>{b}<b>m</b>{a}</div>",
        ["a", ""]
    ),
    case!(
        "float",
        "",
        "content:'f';float:left;width:20px;height:40px;background:lime",
        "",
        "<div class=t>{b}some words here to wrap</div>",
        ["f"]
    ),
    case!(
        "positioned",
        "",
        "",
        "content:'*';position:absolute;background:yellow",
        "<p class=t>ab cd{a}</p>",
        ["*"]
    ),
    // Position among other content.
    case!(
        "around children",
        "",
        "content:'['",
        "content:']'",
        "<div class=t>{b}<p>a</p><p>b</p>{a}</div>",
        ["[", "]"]
    ),
    case!(
        "nested owners",
        "",
        "content:'<'",
        "content:'>'",
        "<b class=t>{b}a<i class=t>{b}b{a}</i>c{a}</b>",
        ["&lt;", "&lt;", "&gt;", "&gt;"]
    ),
    case!(
        "empty owner",
        ".t{background:red}",
        "content:'only'",
        "",
        "<a class=t href=x>{b}</a>",
        ["only"]
    ),
    case!(
        "table cell",
        "",
        "content:'-'",
        "content:'+'",
        "<main style='display:table'><i class=t style='display:table-cell'>{b}a{a}</i><i style='display:table-cell'>b</i></main>",
        ["-", "+"]
    ),
];
