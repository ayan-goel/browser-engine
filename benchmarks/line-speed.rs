//! Two retained widths, including a scalar-limit stress case and short-run controls.
#![deny(unsafe_code)]

#[cfg(allocations)]
#[allow(unsafe_code)]
#[path = "../crates/engine/examples/viewport-alloc/counter.rs"]
mod counter;
#[path = "../crates/engine/examples/offline/fixtures.rs"]
mod fixtures;
#[path = "nested-input.rs"]
mod nested;
#[cfg(replay)]
#[path = "short-replay.rs"]
mod replay;

use engine::layout::Scene;
use engine::paint::{PaintError, Painter, View};
use engine::{css, html, styled};
use fixtures::Fixture;
use std::cell::Cell;
use std::io::{BufRead, BufWriter, Write};
use std::time::Instant;

fn input(name: &str) -> (Fixture, usize) {
    if name.contains('-') {
        return (nested::fixture(name), 1024);
    }
    // Fixed repetitions keep every joined workload within a single 64 KiB document.
    // The 1 px stress case reaches the scalar cap before the right viewport edge.
    let (words, count, size) = match name {
        "short" => ("A Very Tall wall. To AV Words fly. ", 4, 16),
        "latin" => ("A Very Tall wall. To AV Words fly. ", 400, 16),
        "mixed" => ("Déjà vu. À votre café — voilà. ", 400, 16),
        "marks" => ("e\u{301} AV □ 😀 ", 100, 16),
        "limit" => ("i ", 4096, 1),
        _ => return (Fixture::load(name).unwrap(), 1024),
    };
    let html = format!(
        "<style>body{{margin:0;font-size:{size}px}}</style><a href=next>{}</a>",
        words.repeat(count)
    );
    assert!(html.len() <= 65536);
    let fixture = Fixture {
        html,
        nodes: 8,
        elements: 5,
        links: 1,
        rows: None,
        color: false,
    };
    (fixture, if name == "short" { 1024 } else { 2048 })
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let (fixture, width) = input(&name);
    if std::env::args().nth(2).as_deref() == Some("html") {
        print!("{}", fixture.html);
        return;
    }
    let doc = html::parse([fixture.html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|href| fixture.sheet(href));
    assert_eq!(styles.len(), fixture.elements);
    assert_eq!(fixtures::nodes(&doc, |_| true), fixture.nodes);
    let images = fixture.images().unwrap();
    let painter = Painter::new().unwrap();
    let layout = |width: usize| {
        #[cfg(baseline)]
        let measure = |s: &str, f| painter.measure(s, f);
        #[cfg(not(baseline))]
        let measure = painter.line_measure();
        styled::with_images(&doc, &styles, width as f64, &measure, &|id| {
            fixtures::picture(&doc, &images, id)
        })
    };
    let wide = layout(width);
    let narrow = layout(320);
    assert_eq!(wide.links.len(), fixture.links);
    assert_eq!(wide.links, narrow.links);
    if let Some(rows) = fixture.rows {
        assert_eq!(wide.items.len(), rows * 2);
        assert_eq!(narrow.items.len(), rows * 2);
    }
    if name.contains('-') {
        for scene in [&wide, &narrow] {
            nested::check(&name, scene, fixture.links);
        }
    }
    if name == "limit" {
        assert_eq!(wide.runs.len(), 2);
        assert!(wide.runs.iter().all(|run| run.text.len() == 4095));
    }

    #[cfg(allocations)]
    if std::env::args().nth(2).as_deref() == Some("allocations") {
        for (width, expected) in [(width, wide), (320, narrow)] {
            // Include callback construction and all layout work. Exclude setup,
            // the reference pass, scene comparison and final scene drop.
            let (scene, counts) = counter::measure(|| layout(width));
            assert!(scene == expected);
            println!("{name} {width} {} {}", counts.calls, counts.bytes);
        }
        return;
    }

    if std::env::args().nth(2).as_deref() == Some("compare") {
        let mut out = BufWriter::new(std::io::stdout().lock());
        let mut paint = Painter::new().unwrap();
        for (width, scene) in [(width, &wide), (320, &narrow)] {
            let view = View {
                width,
                height: 480,
                scale: 1.,
                scroll: 0.,
                focus: Some(0),
            };
            // Cancel after some items, before the completed frame can escape.
            // Then recover on the same painter and compare with a cold replay.
            let mut remaining = scene.items.len() / 2 + 1;
            let stopped = paint.render_with_cancel(scene, &images, view, || {
                remaining -= 1;
                remaining == 0
            });
            assert_eq!(stopped.unwrap_err(), PaintError::Cancelled);
            let frame = paint.render(scene, &images, view).unwrap();
            let cold = Painter::new()
                .unwrap()
                .render(scene, &images, view)
                .unwrap();
            assert!(frame == cold && frame.len() == width * 480 * 4);
            writeln!(out, "{scene:?}").unwrap();
            out.write_all(&frame).unwrap();
        }
        return out.flush().unwrap();
    }

    let work = |width: usize, expected: &Scene| {
        let calls = Cell::new(0);
        let bytes = Cell::new(0);
        let measured = styled::with_images(
            &doc,
            &styles,
            width as f64,
            &|s, f| {
                calls.set(calls.get() + 1usize);
                bytes.set(bytes.get() + s.len());
                painter.measure(s, f)
            },
            &|id| fixtures::picture(&doc, &images, id),
        );
        assert!(measured == *expected);
        [expected.runs.len(), calls.get(), bytes.get()]
    };
    println!(
        "{name} {} {} {} {width} {:?} {:?}",
        fixture.nodes,
        fixture.html.len(),
        fixture.resource_bytes(),
        work(width, &wide),
        work(320, &narrow)
    );
    #[cfg(replay)]
    let traces = [(width, &wide), (320, &narrow)].map(|(width, expected)| {
        let trace = replay::Trace::default();
        let scene = styled::with_images(
            &doc,
            &styles,
            width as f64,
            &|s, f| trace.measure(&painter, s, f),
            &|id| fixtures::picture(&doc, &images, id),
        );
        assert!(scene == *expected);
        trace.check(&painter);
        trace
    });
    // Use the two-interval protocol of the paint driver. The replay build times traces alone.
    for command in std::io::stdin().lock().lines() {
        assert_eq!(command.unwrap(), "layout");
        let start = Instant::now();
        #[cfg(replay)]
        traces[0].batch(&painter);
        #[cfg(not(replay))]
        let current = layout(width);
        let middle = Instant::now();
        #[cfg(replay)]
        traces[1].batch(&painter);
        #[cfg(not(replay))]
        let resized = layout(320);
        let end = Instant::now();
        #[cfg(not(replay))]
        assert!(current == wide && resized == narrow);
        println!(
            "{} {}",
            (middle - start).as_nanos(),
            (end - middle).as_nanos()
        );
    }
}
