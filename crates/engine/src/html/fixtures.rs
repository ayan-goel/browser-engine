use super::*;
use crate::layout::layout;

#[test]
fn bundled_pages_are_independent_of_chunk_boundaries() {
    let pages: [(&[u8], &str); 2] = [
        (
            include_bytes!("../../../../tests/fixtures/index.html"),
            "Reading the web",
        ),
        (
            include_bytes!("../../../../tests/fixtures/guide.html"),
            "Where the line breaks",
        ),
    ];
    for (page, heading) in pages {
        let baseline = snapshot(&[page]);
        let visible = baseline.runs.join(" ");
        assert_eq!(visible.matches(heading).count(), 1);
        assert!(!visible.contains("unrendered"));
        assert!(visible.contains('→'));
        let singles = page.chunks(1).collect::<Vec<_>>();
        assert_eq!(baseline, snapshot(&singles));
        let mut rest = page;
        let mut irregular = Vec::new();
        for step in [5, 31, 2, 1, 13, 7].into_iter().cycle() {
            if rest.is_empty() {
                break;
            }
            let (chunk, tail) = rest.split_at(step.min(rest.len()));
            irregular.push(chunk);
            rest = tail;
        }
        assert_eq!(baseline, snapshot(&irregular));
    }
}

#[derive(Debug, PartialEq)]
struct Snapshot {
    tokens: Vec<Token>,
    tree: Vec<(String, usize)>,
    runs: Vec<String>,
    links: Vec<String>,
}

fn snapshot(chunks: &[&[u8]]) -> Snapshot {
    let doc = parse(chunks.iter().copied(), None).unwrap();
    // Pin glyph advances so system font changes cannot mask a decoding difference.
    let scene = layout(&doc, 360., &|text, font| {
        text.chars().count() as f64 * font.size * 0.5
    });
    Snapshot {
        tokens: stream(chunks),
        tree: normalized_tree(&doc),
        runs: scene.runs.into_iter().map(|r| r.text).collect(),
        links: scene.links,
    }
}

fn normalized_tree(doc: &Document) -> Vec<(String, usize)> {
    // Preorder plus child counts retains structure and attributes while
    // excluding the document generation, which changes on every parse.
    let mut tree = Vec::new();
    let mut pending = vec![doc.root()];
    while let Some(id) = pending.pop() {
        let node = doc.get(id).unwrap();
        tree.push((format!("{:?}", node.kind), node.children.len()));
        pending.extend(node.children.iter().rev());
    }
    tree
}
