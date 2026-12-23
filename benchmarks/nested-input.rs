//! Synthetic pages use one fixed payload under different formatting contexts.
use super::Fixture;
use std::fmt::Write;

pub fn fixture(name: &str) -> Fixture {
    // Only the paired driver's finite sizes can reach the parser. Change
    // one of depth, breadth or wrapper kind at a time.
    let (kind, rest) = name.split_once('-').unwrap();
    let (depth, rows) = rest.split_once('-').unwrap();
    let depth: usize = depth.parse().unwrap();
    let rows: usize = rows.parse().unwrap();
    assert!(matches!(depth, 1 | 8 | 32 | 64 | 128));
    assert!(matches!(rows, 128 | 512 | 2048));
    let (open, close, wrappers) = match kind {
        "grid" => ("<g>", "</g>", 1),
        "offset" => ("<o>", "</o>", 1),
        "prefix" => ("<g>P", "</g>", 1),
        "inline" => ("<i>", "</i>", 1),
        "table" => ("<t><r><c>", "</c></r></t>", 3),
        "mixed" => ("<t><r><c><f><g><div>", "</div></g></f></c></r></t>", 6),
        _ => panic!("unknown nesting"),
    };
    let mut html = String::from(
        "<style>body{margin:0;line-height:20px}g,o{display:grid}o{padding:.25px .5px}\
         f{display:flex}t{display:inline-table}r{display:table-row}c{display:table-cell}\
         i{display:inline-block}a{display:block;background:#cceeff}</style>",
    );
    html.push_str(&open.repeat(depth));
    for i in 0..rows {
        write!(html, "<a href=d id=i{i}>x</a>").unwrap();
    }
    html.push_str(&close.repeat(depth));
    assert!(html.len() <= 65536);
    Fixture {
        html,
        nodes: 6 + depth * wrappers + 2 * rows + if kind == "prefix" { depth } else { 0 },
        elements: 4 + depth * wrappers + rows,
        links: rows,
        rows: None,
        color: false,
    }
}

pub fn check(name: &str, scene: &engine::layout::Scene, rows: usize) {
    use engine::layout::Paint;
    let depth: usize = name.split('-').nth(1).unwrap().parse().unwrap();
    let prefixes = if name.starts_with("prefix-") {
        depth
    } else {
        0
    };
    let inset = if name.starts_with("offset-") {
        depth as f64 / 4.
    } else {
        0.
    };
    let height = 20. * (prefixes + rows) as f64 + inset * 2.;
    assert_eq!(scene.height, height);
    assert_eq!(scene.anchors.len(), rows);
    assert_eq!(scene.runs.len(), rows + prefixes);
    assert_eq!(scene.items.len(), 2 * rows + prefixes);
    for i in 0..rows {
        let index = prefixes + i;
        let text = &scene.runs[index];
        let y = inset + 20. * index as f64;
        assert_eq!(scene.anchors[&format!("i{i}")], y);
        assert_eq!((text.x, text.y, text.link), (inset * 2., y, Some(i)));
        let item = scene.items[prefixes + 2 * i + 1];
        assert_eq!(item.bounds, text.bounds());
        assert!(matches!(item.paint, Paint::Text { run, .. } if run == index));
    }
}
