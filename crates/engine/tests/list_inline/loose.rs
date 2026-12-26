//! Rules that hold only without a document type.
use super::*;

const CASES: [Case; 7] = [
    (
        "class names ignore case",
        "<style>.Hot{color:red}.cold{color:blue}</style><b class='x HOT'>A</b><b class=Cold>B</b>",
        "<b style='color:red'>A</b><b style='color:blue'>B</b>",
    ),
    (
        "names in a list and in a chain",
        "<style>:is(.A) > #Key.b{color:red}</style><b class=a><i id=KEY class='B b'>A</i></b>",
        "<b><i style='color:red'>A</i></b>",
    ),
    (
        "both spellings compete in source order",
        "<style>.a{color:red}.A{color:blue}</style><b class='A a'>A</b>",
        "<b style='color:blue'>A</b>",
    ),
    (
        "attribute values keep their case",
        "<style>b{color:red}[class=hot]{color:blue}</style><b class=HOT>A</b>",
        "<b style='color:red'>A</b>",
    ),
    (
        "an item without a list",
        "<li>A<li>B",
        "<d><x id=a style='white-space:pre'>• </x>A</d><d><x id=b style='white-space:pre'>• </x>B</d>",
    ),
    (
        "an item in a list inside such an item",
        "<li>A<ul><li>B</ul>",
        "<d><x id=a style='white-space:pre'>• </x>A<l><m1>•</m1>B</l></d>",
    ),
    (
        "a table drops the lines around it",
        "<s>A<table><tr><td>B</table></s>",
        "<s>A</s><table><tr><td>B</table>",
    ),
];

#[test]
fn authored_quirks() {
    check(&CASES, "");
}

#[test]
fn a_document_type_restores_case_and_hanging_markers() {
    let page = |start: &str| {
        format!(
            "{start}{BASE}<style>.Hot{{color:red}}</style><b class=hot>A</b><li style='margin-left:30px'>B"
        )
    };
    let red = |scene: &Scene| pixels(scene, 160).chunks(4).any(|p| p == [255, 0, 0, 255]);
    let (old, new) = (render(&page(""), 160.), render(&page(STANDARD), 160.));
    assert!(red(&old) && !red(&new));
    assert_eq!((old.runs[1].x, old.runs[2].x), (30., 50.));
    assert_eq!((new.runs[1].x, new.runs[2].x), (12., 30.));
}
