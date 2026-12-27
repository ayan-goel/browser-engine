//! Logical and physical declarations compete for the same horizontal LTR box.
use engine::{css, html, styled};

fn bounds(parent: &str, declarations: &str) -> [f64; 4] {
    let page = format!(
        "<!doctype html><style>body{{margin:0;font-size:10px}}\
        section{{position:relative;width:200px;height:100px;{parent}}}\
        a{{display:block;position:absolute;background:red}}</style>\
        <section><a href=x style='{declarations}'></a></section>"
    );
    let doc = html::parse([page.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|_| None);
    let scene = styled::layout(&doc, &styles, 240., &|s, _| s.len() as f64 * 5.);
    let r = scene.link_bounds(0).unwrap_or_default();
    [r.x, r.y, r.width, r.height]
}

#[test]
fn dimensions_and_limits_share_physical_priority() {
    for (rule, w, h) in [
        ("inline-size:40%;block-size:30%", 80., 30.),
        ("INLINE-SIZE:8em;block-size:25px;height:35px", 80., 35.),
        (
            "width:17px!important;inline-size:8em;block-size:25px",
            17.,
            25.,
        ),
        (
            "inline-size:75%;max-inline-size:50%;block-size:4px;min-block-size:2em",
            100.,
            20.,
        ),
        (
            "inline-size:1px;min-inline-size:25%;block-size:90%;max-block-size:calc(50% - 2px)",
            50.,
            48.,
        ),
        (
            "inline-size:90px;max-inline-size:10px;max-width:none;block-size:2em",
            90.,
            20.,
        ),
        ("inline-size:inherit;block-size:inherit", 200., 100.),
        (
            "box-sizing:border-box;padding:4px;border:2px solid;inline-size:40px;block-size:30px",
            40.,
            30.,
        ),
    ] {
        assert_eq!(bounds("", rule), [0., 0., w, h], "{rule}");
    }
}

#[test]
fn each_axis_can_stretch_or_override_one_edge() {
    for (rule, expected) in [
        (
            "inset-inline:10%;inset-block:5px 15px",
            [20., 5., 160., 80.],
        ),
        (
            "inset:0;inset-inline:8px 4px;left:12px;inset-block-end:10px",
            [12., 0., 184., 90.],
        ),
        (
            "inset:0;right:13px!important;inset-inline-end:5px;inset-block-start:-4px",
            [0., -4., 187., 104.],
        ),
        (
            "inset-inline:auto 10px;inset-block:auto 8px;inline-size:40px;block-size:12px",
            [150., 80., 40., 12.],
        ),
        (
            "inset:2px;inset-inline-start:calc(10% - 1px);inset-block:25% 10%",
            [19., 25., 179., 65.],
        ),
        (
            "inset:2px;inset-inline:revert;inset-block:revert-layer;width:20px;height:10px",
            [0., 0., 20., 10.],
        ),
    ] {
        assert_eq!(bounds("", rule), expected, "{rule}");
    }
    // The parent moves by (6, 3). The inherited offsets apply once
    // more inside its padding box and also constrain the far edges.
    assert_eq!(
        bounds(
            "inset:3px 4px 5px 6px",
            "inset:0;inset-inline:inherit;inset-block:inherit"
        ),
        [12., 6., 190., 92.]
    );
}

#[test]
fn variables_expand_and_failed_substitution_resets_only_the_winning_axis() {
    assert_eq!(
        bounds(
            "--box:40px;--shift:4px 8px",
            "inline-size:var(--box);block-size:var(--h,30px);inset-inline:var(--shift);inset-block-start:var(--t,6px)"
        ),
        [4., 6., 40., 30.]
    );
    assert_eq!(
        bounds("", "inset:10px;width:70px;inset-inline:var(--missing)"),
        [0., 10., 70., 80.]
    );
    assert_eq!(
        bounds(
            "",
            "inset:10px;inline-size:40px;inline-size:var(--missing);max-inline-size:var(--m,100px)"
        ),
        [10., 10., 100., 80.]
    );
}

#[test]
fn malformed_pairs_and_unknown_names_leave_all_four_edges_intact() {
    for invalid in [
        "inset-inline:1px 2px 3px",
        "inset-block:1px inherit",
        "inset-inline:0 bogus",
        "inset-inline:4px,5px",
        "inset-block-start:1px 2px",
        "inset-block:2px/**/3px",
        "inset-left:9px",
        "inset-block-before:var(--no)",
        "inset-inline-side:10px",
        "inline-size:3",
        "max-block-size:auto",
        "min-block-size:none",
        "inline-size:-1px",
    ] {
        let rule = format!("inset:1px 2px 3px 4px;{invalid}");
        assert_eq!(bounds("", &rule), [4., 1., 194., 96.], "{invalid}");
    }
}
