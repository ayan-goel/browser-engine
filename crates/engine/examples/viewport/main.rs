#![forbid(unsafe_code)]

#[path = "../offline/fixtures.rs"]
mod fixtures;
#[cfg(test)]
mod tests;

use engine::paint::{Painter, View};
use engine::{css, html, styled};
use fixtures::Fixture;
use std::time::Instant;

const WIDTH: usize = 1024;
const NARROW: usize = 320;
const HEIGHT: usize = 480;
const WARM: usize = 3;
const SAMPLES: usize = 100;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn offset(height: f64) -> Result<f64> {
    if !height.is_finite() || height < (HEIGHT + 1) as f64 {
        return Err("no second viewport".into());
    }
    // Avoid a multiple of the generated row height. Otherwise scrolling
    // a repeated tree can yield the same pixels as staying at the top.
    Ok((height - HEIGHT as f64).floor().min(257.))
}

fn changed(top: &[u8], down: &[u8]) -> bool {
    top.len() == WIDTH * HEIGHT * 4 && down.len() == top.len() && top != down
}

struct Study {
    wide_items: usize,
    narrow_items: usize,
    visits: usize,
    scroll: f64,
    samples: Vec<[u128; 4]>,
}

fn measure(fixture: &Fixture, count: usize) -> Result<Study> {
    let doc = html::parse([fixture.html.as_bytes()], None)?;
    let styles = css::compute(&doc, &|href| fixture.sheet(href));
    let images = fixture.images()?;
    if fixtures::nodes(&doc, |_| true) != fixture.nodes || styles.len() != fixture.elements {
        return Err("wrong document".into());
    }
    let layout = |painter: &Painter, width: usize| {
        styled::with_images(
            &doc,
            &styles,
            width as f64,
            &|s, f| painter.measure(s, f),
            &|id| fixtures::picture(&doc, &images, id),
        )
    };
    let view = |width, scroll| View {
        width,
        height: HEIGHT,
        scale: 1.,
        scroll,
        focus: None,
    };
    let mut reference = Painter::new()?;
    let wide = layout(&reference, WIDTH);
    let narrow = layout(&reference, NARROW);
    if wide.links.len() != fixture.links
        || wide.links != narrow.links
        || (fixture.rows.is_none() && narrow.height <= wide.height)
    {
        return Err("wrong reflow".into());
    }
    let scroll = offset(wide.height)?;
    let top = reference.render(&wide, &images, view(WIDTH, 0.))?;
    let down = reference.render(&wide, &images, view(WIDTH, scroll))?;
    let small = reference.render(&narrow, &images, view(NARROW, scroll))?;
    if !changed(&top, &down) || small.len() != NARROW * HEIGHT * 4 {
        return Err("missing viewport change".into());
    }
    drop(reference);
    // Layout walks the full visible subtree on resize. This count is
    // derived from styles outside the timer, not read from the renderer.
    let visits = fixtures::nodes(&doc, |id| {
        !styles
            .get(&id)
            .is_some_and(|s| s.display == css::Display::None)
    });
    let mut painter = Painter::new()?;
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        // Start each cycle at the top. Reuse the same document, assets,
        // wide scene and painter. Never include the reset or comparisons.
        if painter.render(&wide, &images, view(WIDTH, 0.))? != top {
            return Err("top frame changed".into());
        }
        let start = Instant::now();
        let scrolled = painter.render(&wide, &images, view(WIDTH, scroll))?;
        let painted = Instant::now();
        let next = layout(&painter, NARROW);
        let laid_out = Instant::now();
        let resized = painter.render(&next, &images, view(NARROW, scroll))?;
        let done = Instant::now();
        if next != narrow || scrolled != down || resized != small {
            return Err("retained replay diverged".into());
        }
        samples.push(
            [
                painted - start,
                laid_out - painted,
                done - laid_out,
                done - painted,
            ]
            .map(|d| d.as_nanos()),
        );
    }
    Ok(Study {
        wide_items: wide.items.len(),
        narrow_items: narrow.items.len(),
        visits,
        scroll,
        samples,
    })
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [name] = args.as_slice() else {
        return Err("expected one fixture name".into());
    };
    let fixture = Fixture::load(name)?;
    let study = measure(&fixture, WARM + SAMPLES)?;
    println!(
        "# case={name} nodes={} html={} assets={} offset={} derived_visits={} wide_items={} narrow_items={}",
        fixture.nodes,
        fixture.html.len(),
        fixture.resource_bytes(),
        study.scroll,
        study.visits,
        study.wide_items,
        study.narrow_items
    );
    for (i, [scroll, layout, paint, resize]) in study.samples.iter().enumerate() {
        let (phase, index) = if i < WARM {
            ("warm", i + 1)
        } else {
            ("sample", i + 1 - WARM)
        };
        println!("{name},{phase},{index},{scroll},{layout},{paint},{resize}");
    }
    Ok(())
}
