//! One immutable DOM, fresh width-aware style passes, no retained styles across calls.
#![deny(unsafe_code)]

#[cfg(allocations)]
#[allow(unsafe_code)]
#[path = "../crates/engine/examples/viewport-alloc/counter.rs"]
mod counter;
#[path = "../crates/engine/examples/offline/fixtures.rs"]
mod fixtures;

use engine::paint::{PaintError, Painter, View};
use engine::{css, html, styled};
use fixtures::Fixture;
use std::cell::RefCell;
use std::hint::black_box;
use std::io::{BufRead, BufWriter, Write};
use std::time::Instant;

const THEME: &str = include_str!(env!("CASCADE_CSS"));
const WIDTHS: [usize; 2] = [1024, 320];

fn input(name: &str) -> (Fixture, usize) {
    // Batch short passes to amortize the clock and keep each pair local in time.
    let batch = match name {
        "index" | "guide" => 256,
        "color" => 64,
        "1000" | "classes" => 16,
        "10000" | "theme" => 2,
        "100000" => 1,
        _ => panic!("unknown case"),
    };
    let mut fixture = Fixture::load("1000").unwrap();
    match name {
        "theme" => {
            fixture.html = include_str!(env!("CASCADE_HTML")).to_owned();
            fixture.rows = None;
        }
        "classes" => {
            // Match overlapping subject buckets, equal priorities and repeated
            // tokens on the same tree shape as the simple 1,000-node control.
            fixture.html = format!(
                "<style>div{{color:red}} .item,#lead{{color:blue}} .item{{color:green}}\
                 .label{{background:white}}</style><div id=lead class=item>x</div>{}",
                "<div class='item label item'>x</div>".repeat(496)
            );
        }
        _ => fixture = Fixture::load(name).unwrap(),
    }
    (fixture, batch)
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let (fixture, batch) = input(&name);
    let doc = html::parse([fixture.html.as_bytes()], None).unwrap();
    let nodes = fixtures::nodes(&doc, |_| true);
    let theme = name == "theme";
    let sheet = |href: &str| {
        if theme && href == "theme.css" {
            Some(THEME)
        } else {
            fixture.sheet(href)
        }
    };
    let compute = |width| css::compute_for_width(&doc, &sheet, Default::default(), width as f64);
    let expected = WIDTHS.map(compute);
    let elements = expected[0].0.len();
    if !theme {
        assert_eq!((nodes, elements), (fixture.nodes, fixture.elements));
    }
    assert!(
        expected
            .iter()
            .all(|(s, media)| s.len() == elements && *media == theme)
    );
    let mode = std::env::args().nth(2);
    #[cfg(allocations)]
    if mode.as_deref() == Some("allocations") {
        for (width, reference) in WIDTHS.into_iter().zip(&expected) {
            let (styles, counts) = counter::measure(|| compute(width));
            assert!(styles == *reference);
            println!("{name} {width} {} {}", counts.calls, counts.bytes);
        }
        return;
    }
    if mode.as_deref() == Some("compare") {
        let mut out = BufWriter::new(std::io::stdout().lock());
        let mut painter = Painter::new().unwrap();
        let images = fixture.images().unwrap();
        for (width, (styles, media)) in WIDTHS.into_iter().zip(&expected) {
            let names = RefCell::new(Vec::new());
            let checked = css::compute_for_width(
                &doc,
                &|href| {
                    names.borrow_mut().push(href.to_owned());
                    sheet(href)
                },
                Default::default(),
                width as f64,
            );
            assert!(checked.0 == *styles && checked.1 == *media);
            let linked = names.into_inner();
            match name.as_str() {
                "color" => assert_eq!(linked, ["./color.css"]),
                "theme" => assert_eq!(linked, ["theme.css"]),
                _ => assert!(linked.is_empty()),
            }
            writeln!(out, "{width} {linked:?} {media}").unwrap();
            // Map iteration depends on random hashing. Compare every value
            // in tree order, including metadata and suppressed descendants.
            let mut pending = vec![doc.root()];
            while let Some(id) = pending.pop() {
                let node = doc.get(id).unwrap();
                if matches!(node.kind, html::NodeKind::Element { .. }) {
                    writeln!(out, "{id:?} {:?}", styles[&id]).unwrap();
                }
                pending.extend(node.children.iter().rev());
            }
            let pictures = RefCell::new(Vec::new());
            let scene =
                styled::with_images(&doc, styles, width as f64, &painter.line_measure(), &|id| {
                    pictures.borrow_mut().push(id);
                    fixtures::picture(&doc, &images, id)
                });
            if !theme {
                assert_eq!(scene.links.len(), fixture.links);
            }
            let view = View {
                width,
                height: 480,
                scale: 1.,
                scroll: 0.,
                focus: Some(0),
            };
            let mut left = scene.items.len() / 2 + 1;
            let stopped = painter.render_with_cancel(&scene, &images, view, || {
                left -= 1;
                left == 0
            });
            assert_eq!(stopped.unwrap_err(), PaintError::Cancelled);
            let frame = painter.render(&scene, &images, view).unwrap();
            assert!(
                frame
                    == Painter::new()
                        .unwrap()
                        .render(&scene, &images, view)
                        .unwrap()
            );
            writeln!(out, "{:?} {scene:?}", pictures.into_inner()).unwrap();
            out.write_all(&frame).unwrap();
        }
        return out.flush().unwrap();
    }
    let assets = if theme {
        THEME.len()
    } else {
        fixture.resource_bytes()
    };
    println!(
        "{name} nodes={nodes} elements={elements} rows={:?} html={} assets={assets} batch={batch} computed={}",
        fixture.rows,
        fixture.html.len(),
        size_of::<css::Computed>()
    );
    for command in std::io::stdin().lock().lines() {
        assert_eq!(command.unwrap(), "style");
        let mut times = [0; 2];
        for (i, width) in WIDTHS.into_iter().enumerate() {
            let start = Instant::now();
            for _ in 1..batch {
                black_box(compute(width));
            }
            let result = compute(width);
            times[i] = start.elapsed().as_nanos();
            assert!(result == expected[i]);
        }
        println!("{} {}", times[0], times[1]);
    }
}
