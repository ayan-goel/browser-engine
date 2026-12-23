//! Only a mapped physical file can supply glyph indices for its own outlines.
#![forbid(unsafe_code)]
use engine::{css, html, layout::Font};

const FILE: &str = "bundled/fonts/LiberationSerif-Regular.ttf";

fn request(source: &str, px: u16, block: bool) -> Font {
    let html = format!(
        "<style>@font-face{{font-family:Proof;src:url({source})}}</style>\
        <span id=sample style='font:{px}px Proof,monospace'></span>"
    );
    let doc = html::parse([html.as_bytes()], None).unwrap();
    let policy = css::InlinePolicy {
        block_elements: block,
        block_attributes: false,
    };
    css::compute_with_policy(&doc, &|_| panic!("unexpected lookup"), policy)
        .into_iter()
        .find_map(|(id, style)| {
            let html::NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
                return None;
            };
            (attributes.get("id")? == "sample").then_some(style.font)
        })
        .unwrap()
}

pub fn size(px: u16) -> f64 {
    let font = request(FILE, px, false);
    assert!(!font.mono && !font.bold && !font.italic);
    assert_eq!(font.size, f64::from(px));
    font.size
}

#[test]
fn blocked_or_unknown_sources_cannot_choose_the_shaped_face() {
    assert!(request(FILE, 32, true).mono);
    assert!(request("bundled/fonts/Missing.ttf", 32, false).mono);
    assert!(request("file:///local/unknown.ttf", 32, false).mono);
    assert_eq!(size(32), 32.);
}
