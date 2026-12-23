#![forbid(unsafe_code)]

#[path = "../crates/engine/examples/offline/fixtures.rs"]
mod fixtures;

use engine::layout::{Paint, Scene};
use engine::paint::{Painter, View};
use engine::{css, html, styled};
use fixtures::Fixture;
use std::io::{BufRead, BufWriter, Write};
use std::time::Instant;

fn view(width: usize, scroll: f64) -> View {
    View {
        width,
        height: 480,
        scale: 1.,
        scroll,
        focus: None,
    }
}

fn work(scene: &Scene, view: View) -> [usize; 3] {
    // Count only these fixed, unclipped lists at unit scale. Vertical
    // exclusion of a text box says nothing about the extent of its ink.
    let mut text = 0;
    let mut distant = 0;
    for item in &scene.items {
        assert!(item.clip.is_none());
        let bounds = item.bounds;
        let y = bounds.y - view.scroll;
        if matches!(item.paint, Paint::Text { .. }) {
            text += 1;
        } else if y >= view.height as f64 || y + bounds.height <= 0. {
            distant += 1;
        }
    }
    [scene.items.len(), text, distant]
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let fixture = Fixture::load(&name).unwrap();
    let doc = html::parse([fixture.html.as_bytes()], None).unwrap();
    let styles = css::compute(&doc, &|href| fixture.sheet(href));
    assert_eq!(styles.len(), fixture.elements);
    assert_eq!(fixtures::nodes(&doc, |_| true), fixture.nodes);
    let images = fixture.images().unwrap();
    let mut reference = Painter::new().unwrap();
    let layout = |width| {
        styled::with_images(
            &doc,
            &styles,
            width,
            &|s, f| reference.measure(s, f),
            &|id| fixtures::picture(&doc, &images, id),
        )
    };
    let wide = layout(1024.);
    let narrow = layout(320.);
    assert_eq!(wide.links.len(), fixture.links);
    assert_eq!(wide.links, narrow.links);
    if let Some(rows) = fixture.rows {
        assert_eq!(wide.items.len(), rows * 2);
        assert_eq!(narrow.items.len(), rows * 2);
    }
    let offset = (wide.height - 480.).floor().min(257.);
    assert!(offset > 0.);
    let reset = view(1024, 0.);
    let scroll = view(1024, offset);
    let repaint = view(320, offset);
    let top = reference.render(&wide, &images, reset).unwrap();
    let down = reference.render(&wide, &images, scroll).unwrap();
    let small = reference.render(&narrow, &images, repaint).unwrap();
    assert!(top != down);
    assert_eq!(top.len(), 1024 * 480 * 4);
    assert_eq!(down.len(), top.len());
    assert_eq!(small.len(), 320 * 480 * 4);

    if std::env::args().nth(2).as_deref() == Some("compare") {
        let mut out = BufWriter::new(std::io::stdout().lock());
        writeln!(out, "{wide:?}\n{narrow:?}").unwrap();
        for frame in [top, down, small] {
            out.write_all(&frame).unwrap();
        }
        return out.flush().unwrap();
    }
    drop(reference);
    let mut painter = Painter::new().unwrap();
    println!(
        "{name} {} {} {} {offset} {:?} {:?}",
        fixture.nodes,
        fixture.html.len(),
        fixture.resource_bytes(),
        work(&wide, scroll),
        work(&narrow, repaint)
    );
    // The driver alternates two retained processes. Keep the scroll
    // buffer live through repaint and validate outside the intervals.
    for command in std::io::stdin().lock().lines() {
        assert_eq!(command.unwrap(), "paint");
        assert!(painter.render(&wide, &images, reset).unwrap() == top);
        let start = Instant::now();
        let scrolled = painter.render(&wide, &images, scroll).unwrap();
        let middle = Instant::now();
        let resized = painter.render(&narrow, &images, repaint).unwrap();
        let end = Instant::now();
        assert!(scrolled == down && resized == small);
        println!(
            "{} {}",
            (middle - start).as_nanos(),
            (end - middle).as_nanos()
        );
    }
}
