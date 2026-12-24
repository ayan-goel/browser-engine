//! Each row is a name, the feature and equivalent geometry without it.
pub type Case = (&'static str, &'static str, &'static str);

// Digits advance 10 px and a space 5 px at 20 px in the pinned serif face.
// `s` elements in a reference carry the added space as an explicit margin.
pub const CASES: [Case; 48] = [
    (
        "letter-px",
        "<div style='letter-spacing:3px'>234</div>",
        "<s>2</s><s>3</s><s>4</s>",
    ),
    (
        "letter-em",
        "<div style='letter-spacing:.15em'>234</div>",
        "<s>2</s><s>3</s><s>4</s>",
    ),
    (
        "letter-rem",
        "<div style='letter-spacing:.1875rem'>234</div>",
        "<s>2</s><s>3</s><s>4</s>",
    ),
    (
        "letter-negative",
        "<div style='letter-spacing:-1px'>2 3 4</div>",
        "<u>2</u><u> </u><u>3</u><u> </u><u>4</u>",
    ),
    (
        "letter-inherit",
        "<main style='letter-spacing:3px'><b style='display:contents;font-weight:400'><i style='font:inherit'>23</i></b></main>",
        "<b style='font-weight:400'><s>2</s><s>3</s></b>",
    ),
    (
        "letter-frozen",
        "<main style='letter-spacing:.15em'><div style='font-size:40px'>23</div></main>",
        "<div style='font-size:40px'><s>2</s><s>3</s></div>",
    ),
    (
        "letter-normal",
        "<main style='letter-spacing:9px'><div style='letter-spacing:normal'>234</div></main>",
        "234",
    ),
    (
        "letter-initial",
        "<main style='letter-spacing:9px'><div style='letter-spacing:initial'>234</div></main>",
        "234",
    ),
    (
        "letter-revert",
        "<main style='letter-spacing:3px'><div style='letter-spacing:9px;letter-spacing:revert'>23</div></main>",
        "<s>2</s><s>3</s>",
    ),
    (
        "letter-important",
        "<div style='letter-spacing:3px!important;letter-spacing:9px'>23</div>",
        "<s>2</s><s>3</s>",
    ),
    (
        "letter-percent",
        "<div style='letter-spacing:3px;letter-spacing:20%'>23</div>",
        "<s>2</s><s>3</s>",
    ),
    (
        "letter-number",
        "<div style='letter-spacing:3px;letter-spacing:7'>23</div>",
        "<s>2</s><s>3</s>",
    ),
    (
        "letter-list",
        "<div style='letter-spacing:3px;letter-spacing:5px 5px'>23</div>",
        "<s>2</s><s>3</s>",
    ),
    (
        "letter-wrap",
        "<div style='width:60px;letter-spacing:5px'>234 567 8</div>",
        "<p>2</p><p>3</p><p>4</p><br><p>5</p><p>6</p><p>7</p><br><p>8</p>",
    ),
    (
        "letter-cuts",
        "<div style='width:50px;letter-spacing:5px;overflow-wrap:anywhere'>2345678</div>",
        "<p>2</p><p>3</p><p>4</p><br><p>5</p><p>6</p><p>7</p><br><p>8</p>",
    ),
    (
        "letter-marks",
        "<div style='letter-spacing:3px'>u\u{301}2</div>",
        "<s>u\u{301}</s><s>2</s>",
    ),
    (
        "letter-end",
        "<div style='letter-spacing:5px;text-align:right'>23</div>",
        "<div style='text-align:right'><p>2</p><p>3</p></div>",
    ),
    (
        "letter-link",
        "<a href=x style='background:lime;letter-spacing:3px'>234</a>5",
        "<a href=x style='background:lime'><s>2</s><s>3</s><s>4</s></a>5",
    ),
    (
        "letter-shrink",
        "<a href=x style='display:inline-block;background:lime;letter-spacing:5px'>234</a>",
        "<a href=x style='display:inline-block;background:lime;width:45px'><p>2</p><p>3</p><p>4</p></a>",
    ),
    (
        "letter-cell",
        "<div style='display:table;background:lime;letter-spacing:5px'>23 4</div>",
        "<div style='background:lime;width:55px'><p>2</p><p>3</p><p> </p><p>4</p></div>",
    ),
    (
        "letter-tab",
        "<div style='white-space:pre;letter-spacing:1px'>2\t3</div>",
        "<span style='margin-right:38px'>2</span>3",
    ),
    (
        "word-px",
        "<div style='word-spacing:3px'>23 45 6</div>",
        "23<s> </s>45<s> </s>6",
    ),
    (
        "word-em",
        "<div style='word-spacing:.15em'>23 45</div>",
        "23<s> </s>45",
    ),
    (
        "word-negative",
        "<div style='word-spacing:-1px'>23 45</div>",
        "23<u> </u>45",
    ),
    (
        "word-nbsp",
        "<div style='word-spacing:3px'>23\u{a0}45</div>",
        "23<s>\u{a0}</s>45",
    ),
    (
        "word-collapse",
        "<div style='word-spacing:3px'>23 \n <span>45</span></div>",
        "23<s> </s>45",
    ),
    (
        "word-wrap",
        "<div style='width:50px;word-spacing:10px'>23 45 6</div>",
        "23<br>45<span style='margin-right:10px'> </span>6",
    ),
    (
        "word-letter",
        "<div style='word-spacing:3px;letter-spacing:5px'>2 3</div>",
        "<p>2</p><p><s> </s></p><p>3</p>",
    ),
    (
        "word-reject",
        "<div style='word-spacing:3px;word-spacing:auto'>23 45</div>",
        "23<s> </s>45",
    ),
    (
        "upper",
        "<div style='text-transform:uppercase'>Wave to 23</div>",
        "WAVE TO 23",
    ),
    (
        "upper-expand",
        "<div style='text-transform:uppercase'>stra\u{df}e</div>",
        "STRASSE",
    ),
    (
        "upper-marks",
        "<div style='text-transform:uppercase'>re\u{301}sume\u{e9}</div>",
        "RE\u{301}SUME\u{c9}",
    ),
    (
        "lower",
        "<div style='text-transform:lowercase'>WAVE \u{c9}T\u{c9}</div>",
        "wave \u{e9}t\u{e9}",
    ),
    (
        "capitalize",
        "<div style='text-transform:capitalize'>two words</div>",
        "Two Words",
    ),
    (
        "capital-joins",
        "<div style='text-transform:capitalize'>(don't up-to</div>",
        "(Don't Up-To",
    ),
    (
        "capital-inline",
        "<div style='text-transform:capitalize'>ab<b>cd</b> e<i>f</i></div>",
        "Ab<b>cd</b> E<i>f</i>",
    ),
    (
        "capital-expand",
        "<div style='text-transform:capitalize'>\u{df}a b</div>",
        "Ssa B",
    ),
    (
        "case-none",
        "<main style='text-transform:uppercase'><div style='text-transform:none'>ab</div></main>",
        "ab",
    ),
    (
        "case-escape",
        "<div style='text-transform:upper\\63 ase'>ab</div>",
        "AB",
    ),
    (
        "case-reject",
        "<div style='text-transform:lowercase;text-transform:uppercase full-width'>AB</div>",
        "ab",
    ),
    (
        "indent-px",
        "<div style='text-indent:15px'>23 45 67 89 23 45</div>",
        "<span style='margin-left:15px'>23</span> 45 67 89 23 45",
    ),
    (
        "indent-percent",
        "<div style='width:80px;text-indent:25%'>23 45</div>",
        "<span style='margin-left:20px'>23</span> 45",
    ),
    (
        "indent-negative",
        "<div style='margin-left:20px;text-indent:-10px'>23<br>45</div>",
        "<div style='margin-left:20px'><span style='margin-left:-10px'>23</span><br>45</div>",
    ),
    (
        "indent-center",
        "<div style='text-align:center;text-indent:20px'>23</div>",
        "<div style='text-align:center'><span style='margin-left:20px'>23</span></div>",
    ),
    (
        "indent-blocks",
        "<div style='text-indent:15px'>23<div>45</div>67</div>",
        "<div style='margin-left:15px'>23<br>45</div>67",
    ),
    (
        "indent-shrink",
        "<a href=x style='display:inline-block;background:lime;text-indent:15px'>23</a>",
        "<a href=x style='display:inline-block;background:lime;width:20px;padding-left:15px'>23</a>",
    ),
    (
        "indent-cuts",
        "<div style='width:30px;text-indent:10px;overflow-wrap:anywhere'>23456</div>",
        "<span style='margin-left:10px'>23</span><br>456",
    ),
    (
        "indent-reject",
        "<div style='text-indent:15px;text-indent:9px hanging'>23</div>",
        "<span style='margin-left:15px'>23</span>",
    ),
];
