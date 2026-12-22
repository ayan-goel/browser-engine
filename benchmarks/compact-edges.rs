#![forbid(unsafe_code)]

#[path = "../crates/engine/examples/offline/fixtures.rs"]
mod fixtures;

use engine::css::{self, Computed};
use engine::html::{self, NodeId};
use engine::paint::{Painter, View};
use engine::styled;
use fixtures::Fixture;
use std::io::{BufWriter, Write};
use std::time::Instant;

fn fixture(name: &str) -> Fixture {
    let Some((visibility, density)) = name.split_once('-') else {
        return Fixture::load(name).unwrap();
    };
    // Keep six fixed nodes, then a block/text pair or an empty hidden block.
    // The hidden tree maximizes computed entries independently of paint work.
    let (display, text, rows) = match visibility {
        "visible" => ("block", "x", 49_997),
        "hidden" => ("none", "", 99_994),
        _ => panic!("unknown tree"),
    };
    let mut html = format!(
        "<style>body{{display:{display};margin:0}}div,section{{line-height:20px;background:#cdf;
         margin:1px 2% 3px 4%;padding:4px 3% 2px 1%}}
         section{{margin:calc(1% - 4px) calc(2% + 3px) calc(3% - 2px) calc(4% + 1px);
         padding:calc(4% - 16px) calc(3% + 2px) calc(2% - 3px) calc(1% + 4px)}}</style>"
    );
    let literal = format!("<div>{text}</div>");
    let mixed = format!("<section>{text}</section>");
    for row in 0..rows {
        let calculated = match density {
            "literal" => false,
            "sparse" => row % 100 == 0,
            "dense" => true,
            _ => panic!("unknown density"),
        };
        html.push_str(if calculated { &mixed } else { &literal });
    }
    Fixture {
        html,
        nodes: 100_000,
        elements: rows + 4,
        links: 0,
        rows: Some(rows),
        color: false,
    }
}

fn kib(file: &str, key: &str) -> usize {
    let source = std::fs::read_to_string(file).unwrap();
    let line = source.lines().find_map(|s| s.strip_prefix(key)).unwrap();
    line.split_whitespace().next().unwrap().parse().unwrap()
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let fixture = fixture(&name);
    let doc = html::parse([fixture.html.as_bytes()], None).unwrap();
    let start = Instant::now();
    let styles = css::compute(&doc, &|href| fixture.sheet(href));
    let cascade = start.elapsed();
    let live = kib("/proc/self/smaps_rollup", "Rss:");
    let images = fixture.images().unwrap();
    let mut painter = Painter::new().unwrap();
    let layout = |width| {
        styled::with_images(&doc, &styles, width, &|s, f| painter.measure(s, f), &|id| {
            fixtures::picture(&doc, &images, id)
        })
    };
    let start = Instant::now();
    let wide = layout(1024.);
    let first = start.elapsed();
    let start = Instant::now();
    let narrow = layout(320.);
    let resize = start.elapsed();
    let peak = kib("/proc/self/status", "VmHWM:");
    assert_eq!(styles.len(), fixture.elements);
    assert_eq!(fixtures::nodes(&doc, |_| true), fixture.nodes);
    for scene in [&wide, &narrow] {
        assert_eq!(scene.links.len(), fixture.links);
        if let Some(rows) = fixture.rows {
            let expected = if name.starts_with("hidden-") { 0 } else { rows };
            assert_eq!(scene.runs.len(), expected);
            assert_eq!(scene.items.len(), 2 * expected);
        }
    }

    if std::env::args().nth(2).as_deref() == Some("compare") {
        // Serialize in separate children so frame allocation, serialization
        // and extra I/O cannot influence the measured peaks or timings.
        let mut out = BufWriter::new(std::io::stdout().lock());
        out.write_all(fixture.html.as_bytes()).unwrap();
        for (width, scene) in [(1024, wide), (320, narrow)] {
            writeln!(out, "{scene:?}").unwrap();
            let view = View {
                width,
                height: 1800,
                scale: 1.,
                scroll: 0.,
                focus: None,
            };
            let pixels = painter.render(&scene, &images, view).unwrap();
            assert_eq!(pixels.len(), width * 1800 * 4);
            out.write_all(&pixels).unwrap();
        }
        out.flush().unwrap();
    } else {
        println!(
            "{name} {} {} {} {} {} {} {} {} {} {live} {peak} {} {} {}",
            fixture.html.len(),
            fixture.resource_bytes(),
            fixture.nodes,
            styles.len(),
            styles.capacity(),
            size_of::<Computed>(),
            size_of::<(NodeId, Computed)>(),
            wide.height,
            narrow.height,
            cascade.as_nanos(),
            first.as_nanos(),
            resize.as_nanos()
        );
    }
}
