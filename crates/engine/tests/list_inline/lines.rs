//! Lines along text against thin filled boxes. With 20 px lines at 16 px the
//! baseline is row 15, the text starts at row 1 and a line through it is
//! centered 4.75 px above the baseline.
use super::*;

const CASES: [Case; 18] = [
    (
        "s",
        "<s>AB</s>",
        "AB<d style='height:1px;width:20px;margin:-10px 0 9px;background:black'></d>",
    ),
    (
        "strike and del",
        "A<strike>B</strike><del>C</del>",
        "A<x id=a>BC</x><d style='height:1px;width:20px;margin:-10px 0 9px 10px;background:black'></d>",
    ),
    (
        "overline",
        "<span style='text-decoration:overline'>AB</span>",
        "AB<d style='height:1px;width:20px;margin:-20px 0 19px;background:black'></d>",
    ),
    (
        "underline color",
        "<span style='text-decoration:underline red'>AB</span>",
        "AB<d style='height:1px;width:20px;margin:-4px 0 3px;background:red'></d>",
    ),
    (
        "thickness",
        "<span style='text-decoration:line-through 3px lime'>AB</span>",
        "AB<d style='height:3px;width:20px;margin:-11px 0 8px;background:lime'></d>",
    ),
    (
        "relative thickness",
        "<span style='text-decoration:line-through;text-decoration-thickness:25%'>AB</span>",
        "AB<d style='height:4px;width:20px;margin:-12px 0 8px;background:black'></d>",
    ),
    (
        "zero thickness still shows",
        "<span style='text-decoration:line-through 0'>AB</span>",
        "AB<d style='height:1px;width:20px;margin:-10px 0 9px;background:black'></d>",
    ),
    (
        "several lines in any order",
        "<span style='text-decoration:solid line-through blue overline'>AB</span>",
        "AB<d style='height:1px;width:20px;margin:-20px 0 9px;background:blue'></d>\
         <d style='height:1px;width:20px;margin-bottom:9px;background:blue'></d>",
    ),
    (
        "longhands",
        "<span style='text-decoration-line:overline line-through;text-decoration-color:red;text-decoration-style:solid'>AB</span>",
        "AB<d style='height:1px;width:20px;margin:-20px 0 9px;background:red'></d>\
         <d style='height:1px;width:20px;margin-bottom:9px;background:red'></d>",
    ),
    (
        "a nested element cannot remove a line",
        "<s>A<b style='text-decoration:none;font-weight:400'>B</b></s>",
        "AB<d style='height:1px;width:20px;margin:-10px 0 9px;background:black'></d>",
    ),
    (
        "an own line can be removed",
        "<s style='text-decoration:none'>AB</s>",
        "AB",
    ),
    (
        "a line keeps the color of its owner",
        "<s>A<i style='font-style:normal;color:red'>B</i></s>",
        "A<x style='color:red'>B</x><d style='height:1px;width:20px;margin:-10px 0 9px;background:black'></d>",
    ),
    (
        "nested lines keep their own colors",
        "<span style='text-decoration:overline blue'>A<s style='text-decoration-color:red'>B</s></span>",
        "A<x id=a>B</x><d style='height:1px;width:20px;margin:-20px 0 9px;background:blue'></d>\
         <d style='height:1px;width:10px;margin:0 0 9px 10px;background:red'></d>",
    ),
    (
        "atomic boxes stay clear",
        "<s>A<span style='display:inline-block'>B</span></s>",
        "A<x id=a>B</x><d style='height:1px;width:10px;margin:-10px 0 9px;background:black'></d>",
    ),
    (
        "the shorthand resets color and thickness",
        "<span style='text-decoration:line-through 5px red;text-decoration:line-through'>AB</span>",
        "AB<d style='height:1px;width:20px;margin:-10px 0 9px;background:black'></d>",
    ),
    (
        "unsupported syntax is rejected as a whole",
        "<span style='text-decoration:overline;text-decoration:line-through wavy;text-decoration:underline underline;\
         text-decoration:none line-through;text-decoration-line:blink;text-decoration-thickness:-2px'>AB</span>",
        "AB<d style='height:1px;width:20px;margin:-20px 0 19px;background:black'></d>",
    ),
    (
        "a variable supplies the color",
        "<span style='--c:red;text-decoration:line-through var(--c)'>AB</span>",
        "AB<d style='height:1px;width:20px;margin:-10px 0 9px;background:red'></d>",
    ),
    (
        "spaces between struck words",
        "<s>A B</s>",
        "A B<d style='height:1px;width:30px;margin:-10px 0 9px;background:black'></d>",
    ),
];

#[test]
fn authored_text_lines() {
    check(&CASES, STANDARD);
}
