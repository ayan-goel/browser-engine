//! Hand-authored combinations from navigation, article and account layouts.
use engine::{css, html, layout::Paint, styled};
use std::collections::HashSet;

struct Pattern {
    attrs: &'static str,
    selector: &'static str,
    rule: &'static str,
    title: &'static str,
    // Each row has an independently tabulated outer x, width and ink x.
    wide: [i32; 3],
    narrow: [i32; 3],
}

const PATTERNS: [Pattern; 12] = [
    Pattern {
        attrs: "role=navigation",
        selector: "[role=navigation]",
        rule: "width:100%;text-align:center",
        title: "Queues",
        wide: [0, 320, 138],
        narrow: [0, 160, 58],
    },
    Pattern {
        attrs: "data-col=amount",
        selector: "[data-col='amount']",
        rule: "width:50%;margin-left:auto;text-align:right",
        title: "$24.00",
        wide: [160, 160, 264],
        narrow: [80, 80, 104],
    },
    Pattern {
        attrs: "aria-current=page",
        selector: "[aria-current=page]",
        rule: "width:50%;margin:0 auto;text-align:center",
        title: "Home",
        wide: [80, 160, 146],
        narrow: [40, 80, 66],
    },
    Pattern {
        attrs: "class='meta tag'",
        selector: "[class~=tag]",
        rule: "float:right;width:80px;text-align:end",
        title: "Rust",
        wide: [240, 80, 280],
        narrow: [80, 80, 120],
    },
    Pattern {
        attrs: "data-menu=edit-tools",
        selector: "[data-menu|=edit]",
        rule: "position:absolute;width:100%;text-align:end",
        title: "Edit",
        wide: [0, 320, 280],
        narrow: [0, 160, 120],
    },
    Pattern {
        attrs: "title=PDF",
        selector: "[title='pdf' i]",
        rule: "display:inline-block;width:96px;text-align:center",
        title: "Read",
        wide: [0, 96, 34],
        narrow: [0, 96, 34],
    },
    Pattern {
        attrs: "data-action=save-changes",
        selector: "[data-action^=save]",
        rule: "width:75%;margin-left:10%;text-align:end",
        title: "Save",
        wide: [32, 240, 232],
        narrow: [16, 120, 96],
    },
    Pattern {
        attrs: "data-file=weekly.csv",
        selector: "[data-file$='.csv']",
        rule: "width:100px;margin:0 auto;text-align:right",
        title: "Report",
        wide: [110, 100, 154],
        narrow: [30, 100, 74],
    },
    Pattern {
        attrs: "aria-invalid=true",
        selector: "[aria-invalid=true]",
        rule: "width:100%;text-align:start;padding-left:10%",
        title: "Fix",
        wide: [0, 320, 34],
        narrow: [0, 160, 18],
    },
    Pattern {
        attrs: "data-theme=night",
        selector: "[data-theme]",
        rule: "width:100%;text-align:center;padding:2px 10%",
        title: "Theme",
        wide: [0, 320, 140],
        narrow: [0, 160, 60],
    },
    Pattern {
        attrs: "data-state='read now'",
        selector: "[data-state~=now]",
        rule: "width:50%;text-align:right;padding-right:5%",
        title: "Read",
        wide: [0, 160, 110],
        narrow: [0, 80, 38],
    },
    Pattern {
        attrs: "lang=en-GB role=note",
        selector: "[lang|=en][role=note]",
        rule: "width:75%;margin-left:auto;text-align:center",
        title: "Source",
        wide: [80, 240, 178],
        narrow: [40, 120, 78],
    },
];

#[test]
fn link_boxes_follow_their_attribute_selected_content_width() {
    let mut seen = HashSet::new();
    let mut failures = Vec::new();
    for p in PATTERNS {
        assert!(seen.insert(p.selector));
        let source = format!(
            "<style>body{{margin:0;line-height:20px}}div{{width:20px;text-align:left}}\
             {}{{box-sizing:border-box;border:2px solid black;background:red;padding:2px 6px 2px 10px;{}}}\
             </style><div {}><a href=details>{}</a></div>",
            p.selector, p.rule, p.attrs, p.title
        );
        let doc = html::parse([source.as_bytes()], None).unwrap();
        let styles = css::compute(&doc, &|_| panic!("unexpected sheet"));
        // Reuse one map across resize. Fixed ASCII advances isolate box
        // math from font selection, shaping and glyph rasterization.
        for (width, expected) in [(320., p.wide), (160., p.narrow)] {
            let scene = styled::layout(&doc, &styles, width, &|text, _| text.len() as f64 * 8.);
            let item = scene
                .items
                .iter()
                .find(|item| item.paint == Paint::Fill { color: 0xff0000ff })
                .unwrap();
            let link = scene.link_bounds(0).unwrap();
            let actual = [item.bounds.x, item.bounds.width, link.x];
            if actual != expected.map(f64::from) {
                failures.push((p.selector, width, expected, actual));
            }
            assert_eq!(scene.links, ["details"]);
            assert_eq!(
                (link.y, link.height, link.width),
                (4., 20., p.title.len() as f64 * 8.)
            );
            assert_eq!(scene.hit_test(link.x - 0.5, 4.), None);
            assert_eq!(scene.hit_test(link.x, 4.), Some(0));
            assert_eq!(scene.hit_test(link.x + link.width, 4.), None);
            assert_eq!(scene.hit_test(link.x, 24.), None);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(seen.len(), 12);
    println!("Local page patterns: 12 passed, 0 failed, 0 skipped");
}
