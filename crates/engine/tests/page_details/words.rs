//! Where a line may break inside a word.
use super::Case;

pub const CASES: &[Case] = &[
    (
        "at 60 px",
        "<div style='width:60px'>The well-known state-of-the-art mother-in-law costs 10-20 or -5 units</div>",
        &[
            ("The", 0.00, 9.5),
            ("well-known", 0.00, 29.5),
            ("state-of-the-art", 0.00, 69.5),
            ("mother-in-law", 0.00, 109.5),
            ("costs", 0.00, 149.5),
            ("10-20", 36.00, 149.5),
            ("or", 20.00, 169.5),
            ("-5", 37.33, 169.5),
            ("units", 0.00, 189.5),
        ],
    ),
    (
        "at 100 px",
        "<div style='width:100px'>The well-known state-of-the-art mother-in-law costs 10-20 or -5 units</div>",
        &[
            ("The", 0.00, 9.5),
            ("well-known", 28.88, 9.5),
            ("state-of-the-art", 47.55, 29.5),
            ("mother-in-law", 0.00, 69.5),
            ("costs", 0.00, 89.5),
            ("10-20", 36.00, 89.5),
            ("or", 77.33, 89.5),
            ("-5", 0.00, 109.5),
            ("units", 17.33, 109.5),
        ],
    ),
    (
        "at 150 px",
        "<div style='width:150px'>The well-known state-of-the-art mother-in-law costs 10-20 or -5 units</div>",
        &[
            ("The", 0.00, 9.5),
            ("well-known", 28.88, 9.5),
            ("state-of-the-art", 109.30, 9.5),
            ("mother-in-law", 64.41, 29.5),
            ("costs", 27.09, 49.5),
            ("10-20", 63.09, 49.5),
            ("or", 104.42, 49.5),
            ("-5", 121.75, 49.5),
            ("units", 0.00, 69.5),
        ],
    ),
    (
        "dashes",
        "<div style='width:60px'>said—quite loudly—that pages 30–41</div>",
        &[
            ("said—quite", 0.00, 9.5),
            ("loudly—that", 0.00, 49.5),
            ("pages", 0.00, 89.5),
            ("30–41", 0.00, 109.5),
        ],
    ),
    (
        "options",
        "<div style='width:40px'>--long-flag a--b (semi-auto)</div>",
        &[
            ("--long-flag", 0.00, 9.5),
            ("a--b", 0.00, 69.5),
            ("(semi-auto)", 0.00, 89.5),
        ],
    ),
    (
        "questions",
        "<div style='width:50px'>what?yes wait…what</div>",
        &[("what?yes", 0.00, 9.5), ("wait…what", 0.00, 49.5)],
    ),
    (
        "addresses stay whole",
        "<div style='width:50px'>and/or a.b/c,d;e:f</div>",
        &[("and/or", 0.00, 9.5), ("a.b/c,d;e:f", 0.00, 29.5)],
    ),
    (
        "wbr",
        "<div style='width:50px'>super<wbr>cali<wbr>frag x</div>",
        &[
            ("super", 0.00, 9.5),
            ("cali", 0.00, 29.5),
            ("frag", 23.09, 29.5),
            ("x", 0.00, 49.5),
        ],
    ),
    (
        "zero width space",
        "<div style='width:50px'>super&#8203;cali&#8203;frag x</div>",
        &[
            ("super\u{200B}cali\u{200B}frag", 0.00, 9.5),
            ("x", 0.00, 49.5),
        ],
    ),
    (
        "table columns",
        "<div style='width:120px'><table cellspacing=0 cellpadding=0><tr><td>one-two-three<td>four five six seven</table></div>",
        &[
            ("one-two-three", 0.00, 9.5),
            ("four", 53.25, 19.5),
            ("five", 83.91, 19.5),
            ("six", 53.25, 39.5),
            ("seven", 75.92, 39.5),
        ],
    ),
    (
        "nowrap keeps the word",
        "<div style='width:40px;white-space:nowrap'>well-known z</div>",
        &[("well-known", 0.00, 9.5), ("z", 80.42, 9.5)],
    ),
    (
        "float fits one line",
        "<div style='float:left'>a-b</div>c",
        &[("a-b", 0.00, 9.5), ("c", 20.44, 9.5)],
    ),
];
