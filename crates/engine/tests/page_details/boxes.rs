//! Groups, sections and controls with their browser defaults.
use super::Case;

pub const CASES: &[Case] = &[
    (
        "legend on the border",
        "<fieldset><legend>a</legend>b</fieldset>c",
        &[("a", 18.00, 9.5), ("b", 16.00, 35.1), ("c", 0.00, 67.1)],
    ),
    (
        "tall legend",
        "<fieldset><legend>a<br>b<br>c</legend>d</fieldset>e",
        &[
            ("a", 18.00, 9.5),
            ("b", 18.00, 29.5),
            ("c", 18.00, 49.5),
            ("d", 16.00, 75.1),
            ("e", 0.00, 107.1),
        ],
    ),
    (
        "group without a legend",
        "<fieldset>a</fieldset>b",
        &[("a", 16.00, 17.1), ("b", 0.00, 49.1)],
    ),
    (
        "legend and a field",
        "<fieldset style='margin-top:12px'><legend>a</legend><label style='display:block;margin-top:10px'>b</label></fieldset>c",
        &[("a", 18.00, 21.5), ("b", 16.00, 57.1), ("c", 0.00, 89.1)],
    ),
    (
        "open section",
        "<details open><summary>a</summary>b</details>c",
        &[("a", 16.94, 9.5), ("b", 0.00, 29.5), ("c", 0.00, 49.5)],
    ),
    (
        "section text sizes",
        "<details open style='font-size:30px;line-height:40px'><summary>a</summary>b</details>c",
        &[("a", 31.80, 19.5), ("b", 0.00, 59.5), ("c", 0.00, 89.5)],
    ),
    (
        "no closed dialog",
        "<dialog>x</dialog><hgroup>a</hgroup>b<search>c</search>",
        &[("a", 0.00, 9.5), ("b", 0.00, 29.5), ("c", 0.00, 49.5)],
    ),
    (
        "button with rich text",
        "<div>a</div><button style='font:inherit;padding:0;border:0'>b<b>c</b></button>",
        &[("a", 0.00, 9.5), ("b", 0.00, 29.5), ("c", 8.00, 29.5)],
    ),
    (
        "control font",
        "<div style='font-size:30px;line-height:40px'>a<button style='padding:0;border:0;font-family:serif'>bb</button>c</div>d",
        &[
            ("a", 0.00, 19.5),
            ("bb", 13.33, 25.5),
            ("c", 26.66, 19.5),
            ("d", 0.00, 49.5),
        ],
    ),
    (
        "checkbox and radio",
        "<input type=checkbox>a<input type=radio>b<br>c",
        &[("a", 20.00, 10.5), ("b", 48.11, 10.5), ("c", 0.00, 30.5)],
    ),
    (
        "stretched field",
        "<input style='width:100px;font:inherit;padding:5px;border:1px solid'>a<br>b",
        &[("a", 112.00, 15.5), ("b", 0.00, 41.5)],
    ),
];
