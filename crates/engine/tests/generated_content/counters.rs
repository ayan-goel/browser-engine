//! Counter scopes. The literal column spells out each rendered value.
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
    case!(
        "numbered sections",
        "main{counter-reset:s}",
        "counter-increment:s;content:counter(s) '. '",
        "",
        "<main><h4 class=t>{b}A</h4><h4 class=t>{b}B</h4><h4 class=t>{b}C</h4></main>",
        ["1. ", "2. ", "3. "]
    ),
    case!(
        "start and step",
        "main{counter-reset:n 10}.t{counter-increment:n -3}",
        "",
        "content:counter(n, decimal)",
        "<main><p class=t>a{a}</p><p class=t>b{a}</p></main>",
        ["7", "4"]
    ),
    case!(
        "nested reset",
        "ul{counter-reset:i;margin:0;padding:0}li{display:block;counter-increment:i}",
        "content:counter(i) ' '",
        "",
        "<ul><li class=t>{b}a<ul><li class=t>{b}b</li><li class=t>{b}c</li></ul></li><li class=t>{b}d</li></ul>",
        ["1 ", "1 ", "2 ", "2 "]
    ),
    case!(
        "implicit counter",
        "",
        "counter-increment:q;content:counter(q)",
        "",
        "<div><p class=t>{b}a</p></div><p class=t>{b}b</p>",
        ["1", "1"]
    ),
    case!(
        "unset counter",
        "",
        "content:'[' counter(none-yet) ']'",
        "",
        "<p class=t>{b}a</p>",
        ["[0]"]
    ),
    case!(
        "after its descendants",
        "main{counter-reset:c}i{counter-increment:c}",
        "content:counter(c) ':'",
        "content:'/' counter(c)",
        "<main><p class=t>{b}<i>x</i><i>y</i>{a}</p></main>",
        ["0:", "/2"]
    ),
    case!(
        "sibling scope",
        "h4{counter-reset:p}.t{counter-increment:p}",
        "content:counter(p) ' '",
        "",
        "<h4>A</h4><p class=t>{b}a</p><p class=t>{b}b</p><h4>B</h4><p class=t>{b}c</p>",
        ["1 ", "2 ", "1 "]
    ),
    case!(
        "hidden elements",
        "main{counter-reset:v}.t,u{counter-increment:v}",
        "content:counter(v) ' '",
        "",
        "<main><p class=t>{b}a</p><u style='display:none'>x</u><u style='display:contents'></u><p class=t>{b}b</p></main>",
        ["1 ", "3 "]
    ),
    case!(
        "several names",
        "main{counter-reset:a 1 b 5}",
        "counter-increment:a b 2;content:counter(a) '-' counter(b) ' '",
        "",
        "<main><p class=t>{b}x</p><p class=t>{b}y</p></main>",
        ["2-7 ", "3-9 "]
    ),
    case!(
        "box opens a scope",
        "",
        "counter-reset:k 4;content:''",
        "counter-increment:k;content:counter(k)",
        "<p class=t>{b}a{a}</p><p class=t>{b}b{a}</p>",
        ["", "5", "", "5"]
    ),
];

#[test]
fn unsupported_operations_leave_the_earlier_declaration() {
    let text = |rule: &str| {
        let rules = format!("main{{counter-reset:n 5}}p{{{rule}}}p::before{{content:counter(n)}}");
        super::render(&rules, "<main><p>").runs[0].text.clone()
    };
    for (rule, value) in [
        ("counter-increment:n", "6"),
        ("counter-increment:n 2147483647", "2147483647"),
        ("counter-reset:n", "0"),
        ("counter-reset:N", "5"),
        ("counter-increment:n;counter-increment:none", "5"),
        ("counter-increment:n;counter-increment:initial", "5"),
        ("counter-increment:n;counter-increment:inherit", "6"),
        ("counter-increment:n;counter-increment:n 1.5", "6"),
        ("counter-increment:n;counter-increment:n 1 2", "6"),
        ("counter-increment:n;counter-increment:3 n", "6"),
        ("counter-increment:n;counter-increment:n 3px", "6"),
        ("counter-increment:n;counter-increment:n 2147483648", "6"),
        ("counter-increment:n;counter-increment:n none", "6"),
        ("counter-increment:n;counter-reset:reversed(n)", "6"),
        ("counter-increment:a b c d e f g n", "6"),
        ("counter-increment:a b c d e f g h n", "5"),
    ] {
        assert_eq!(text(rule), value, "{rule}");
    }
}

#[test]
fn a_new_counter_past_the_active_limit_is_ignored() {
    let value = |depth: usize| {
        // Each wrapper opens one more scope of a shared name.
        let rules = "div{counter-reset:x}p{counter-reset:n 7}p::before{content:counter(n)}";
        let body = format!("{}<p>", "<div>".repeat(depth));
        super::render(rules, &body).runs[0].text.clone()
    };
    assert_eq!([value(62), value(63), value(64)], ["7", "7", "0"]);
}
