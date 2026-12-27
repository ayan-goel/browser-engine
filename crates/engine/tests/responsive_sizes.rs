//! Resize the same computed page across both sides of each comparison.
use engine::{css, html, styled};

fn check(rule: &str, expected: [f64; 3]) {
    let page = format!(
        "<!doctype html><style>html{{font-size:16px}}body{{margin:0;font-size:10px;--g:12px}}\
        a{{display:block;background:red;height:10px;width:35px;{rule}}}</style><a href=x></a>"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    for (width, used) in [80., 240., 600.].into_iter().zip(expected) {
        let scene = styled::layout(&doc, &styles, width, &|_, _| 0.);
        let rect = scene.link_bounds(0).unwrap();
        assert_eq!(rect.width, used, "{rule} at {width}");
        assert_eq!(scene.hit_test(used - 0.5, 5.), Some(0));
        assert_eq!(scene.hit_test(used, 5.), None);
    }
}

#[test]
fn comparisons_follow_the_containing_box_and_fonts() {
    for (rule, widths) in [
        ("width:min(100% - 2rem, 300px)", [48., 208., 300.]),
        (
            "inline-size:MAX(9em, calc(50% - var(--g)))",
            [90., 108., 288.],
        ),
        ("width:clamp(6em,50%,12rem)", [60., 120., 192.]),
        ("width:min(20rem,50%,15em)", [40., 120., 150.]),
        ("width:max(1px,8em,25% + 10px)", [80., 80., 160.]),
        ("width:clamp(200px,50%,100px)", [200.; 3]),
        ("width:clamp(2em, 1rem + 1em, 40px)", [26.; 3]),
        ("width:min(1rem + 1em)", [26.; 3]),
        ("width:var(--w, min(50%, 10em))", [40., 100., 100.]),
        (
            "width:min(50%, 200px);min-width:60px;max-width:180px",
            [60., 120., 180.],
        ),
        (
            "box-sizing:border-box;border:2px solid;padding:4px;width:clamp(20px,50%,200px)",
            [40., 120., 200.],
        ),
    ] {
        check(rule, widths);
    }
}

#[test]
fn unsupported_or_incomplete_comparisons_do_not_override_the_fallback() {
    for bad in [
        "min()",
        "max(5px,)",
        "min(,10px)",
        "min(10px 12px)",
        "min(50%,40%)",
        "clamp(0px,1px)",
        "clamp(1px,10%,20px,40px)",
        "clamp(10%,12px,20px)",
        "max(5px,0)",
        "min(2px,10% +2px)",
        "max(2px,min(5px,9px))",
        "clamp(1px,2px,auto)",
    ] {
        check(&format!("width:{bad}"), [35.; 3]);
    }
}

#[test]
fn one_budget_covers_all_arguments() {
    for count in [31, 32, 33] {
        let values = vec!["2px"; count].join(",");
        check(
            &format!("width:min({values})"),
            [if count <= 32 { 2. } else { 35. }; 3],
        );
        let terms = vec!["1px"; count - 1].join(" + ");
        check(
            &format!("width:max(3px,calc({terms}))"),
            [if count <= 32 { (count - 1) as f64 } else { 35. }; 3],
        );
    }
    for bytes in [1023, 1024, 1025] {
        let args = format!("2px,3px{}", " ".repeat(bytes - 7));
        check(
            &format!("width:min({args})"),
            [if bytes <= 1024 { 2. } else { 35. }; 3],
        );
    }
}

#[test]
fn inherited_comparisons_keep_the_original_font_but_use_the_child_basis() {
    let html =
        b"<!doctype html><body style='margin:0'><main style='font-size:10px;width:min(75%,18em);\
        height:clamp(25px,50%,120px)'><a href=x style='display:block;background:blue;\
        font-size:24px;width:inherit;height:inherit'><div style='height:9px'></div></a></main>";
    let doc = html::parse([html.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    for (width, used) in [(120., 67.5), (400., 135.)] {
        let scene = styled::layout(&doc, &styles, width, &|_, _| 0.);
        let r = scene.link_bounds(0).unwrap();
        assert_eq!((r.width, r.height), (used, 9.));
    }
}

#[test]
fn stretched_grid_children_compare_against_the_final_height() {
    let html = b"<!doctype html><body style='margin:0'><main style='display:grid;grid-template-columns:100px 100px'>\
        <section><a href=x style='display:block;background:blue;width:max(30%,44px);\
        block-size:clamp(25px,70%,60px)'></a></section><div style='height:80px'></div></main>";
    let doc = html::parse([html.as_slice()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::layout(&doc, &styles, 200., &|_, _| 0.);
    let r = scene.link_bounds(0).unwrap();
    assert_eq!((r.width, r.height), (44., 56.));
}
