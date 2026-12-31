//! Default sizes, units and line heights of text.
use super::Case;

pub const CASES: &[Case] = &[
    (
        "code is smaller",
        "<code>ab</code>c<br>d",
        &[("ab", 0.00, 11.0), ("c", 19.20, 9.5), ("d", 0.00, 30.5)],
    ),
    (
        "code of its own size",
        "<code style='font-size:16px'>ab</code>c",
        &[("ab", 0.00, 11.0), ("c", 19.20, 9.5)],
    ),
    (
        "code in a heading",
        "<h2 style='margin:0'>a <code>b</code> c</h2>d",
        &[
            ("a", 0.00, 10.0),
            ("b", 18.00, 11.5),
            ("c", 38.41, 10.0),
            ("d", 0.00, 31.5),
        ],
    ),
    (
        "serif inside code",
        "<pre style='margin:0'>a <i style='font-family:serif'>bb</i> c</pre>",
        &[("a", 0.00, 11.0), ("bb", 19.20, 9.5), ("c", 44.80, 11.0)],
    ),
    (
        "named fallback",
        "<code style='font-family:monospace,monospace'>abc</code>d",
        &[("abc", 0.00, 11.0), ("d", 28.81, 9.5)],
    ),
    (
        "named sizes",
        "<b style='font-size:x-large'>aa</b><b style='font-size:small'>bb</b><b style='font-size:larger'>cc</b><b style='font-size:xx-small'>dd</b>e",
        &[
            ("aa", 0.00, 10.0),
            ("bb", 24.00, 13.5),
            ("cc", 38.47, 11.5),
            ("dd", 55.52, 15.0),
            ("e", 65.53, 12.5),
        ],
    ),
    (
        "print units",
        "<p style='margin:0;padding-left:12pt'>a<p style='margin:0;padding-left:1in'>b<p style='margin:0;padding-left:2cm'>c<p style='margin:0;padding-left:25.4mm'>d",
        &[
            ("a", 16.00, 9.5),
            ("b", 96.00, 29.5),
            ("c", 75.58, 49.5),
            ("d", 96.00, 69.5),
        ],
    ),
    (
        "normal lines",
        "<div style='line-height:normal'>a<br>b<h1 style='margin:0'>c</h1><pre style='margin:0'>d\ne</pre></div>f",
        &[
            ("a", 0.00, 8.5),
            ("b", 0.00, 26.5),
            ("c", 0.00, 54.0),
            ("d", 0.00, 82.0),
            ("e", 0.00, 100.0),
            ("f", 0.00, 118.5),
        ],
    ),
    (
        "mixed sizes share a baseline",
        "a<span style='font-size:32px'>b</span><span style='font-size:9px'>c</span><br>d",
        &[
            ("a", 0.00, 15.5),
            ("b", 7.11, 10.0),
            ("c", 23.11, 18.0),
            ("d", 0.00, 37.5),
        ],
    ),
    (
        "font element",
        "<font size=5>a</font><font size=1>b</font><font size=+2>c</font>d",
        &[
            ("a", 0.00, 10.0),
            ("b", 10.66, 14.5),
            ("c", 15.66, 10.0),
            ("d", 26.31, 12.5),
        ],
    ),
    (
        "unknown family",
        "<p style='margin:0;font-family:Nowhere Serif,\"No Such\"'>ab c</p>d",
        &[("ab", 0.00, 9.5), ("c", 19.09, 9.5), ("d", 0.00, 29.5)],
    ),
];
