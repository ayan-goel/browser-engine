#![deny(unsafe_code)]

#[allow(unsafe_code)]
mod counter;
#[path = "../offline/fixtures.rs"]
mod fixtures;

use counter::{Counts, measure};
use engine::paint::{Painter, View};
use engine::{css, html, styled};
use fixtures::Fixture;

const WIDTH: usize = 1024;
const NARROW: usize = 320;
const HEIGHT: usize = 480;
const WARM: usize = 3;
const SAMPLES: usize = 100;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn view(width: usize, scroll: f64) -> View {
    View {
        width,
        height: HEIGHT,
        scale: 1.,
        scroll,
        focus: None,
    }
}

fn run(name: &str, cycles: usize) -> Result<Vec<[Counts; 3]>> {
    let fixture = Fixture::load(name)?;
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
            &painter.line_measure(),
            &|id| fixtures::picture(&doc, &images, id),
        )
    };

    // Match ADR 117 without instrumenting its timing binary. Prepare the
    // reference on a separate painter so its mask cache cannot warm ours.
    let mut reference = Painter::new()?;
    let wide = layout(&reference, WIDTH);
    let narrow = layout(&reference, NARROW);
    if wide.links.len() != fixture.links
        || wide.links != narrow.links
        || (fixture.rows.is_none() && narrow.height <= wide.height)
        || !wide.height.is_finite()
        || wide.height < (HEIGHT + 1) as f64
    {
        return Err("wrong reflow".into());
    }
    // The non-row-aligned offset distinguishes repeated rows from the top.
    let offset = (wide.height - HEIGHT as f64).floor().min(257.);
    let top = reference.render(&wide, &images, view(WIDTH, 0.))?;
    let down = reference.render(&wide, &images, view(WIDTH, offset))?;
    let small = reference.render(&narrow, &images, view(NARROW, offset))?;
    if top == down
        || top.len() != WIDTH * HEIGHT * 4
        || down.len() != top.len()
        || small.len() != NARROW * HEIGHT * 4
    {
        return Err("invalid reference frames".into());
    }
    drop(reference);

    // This traversal checks predicted work against the timing study.
    // It observes styles outside the counter, without instrumenting layout.
    let visits = fixtures::nodes(&doc, |id| {
        !styles
            .get(&id)
            .is_some_and(|s| s.display == css::Display::None)
    });
    let mut painter = Painter::new()?;
    let mut rows = Vec::with_capacity(cycles);
    for _ in 0..cycles {
        // Reset outside the intervals, including on the first cycle. Keep
        // the scroll buffer and new scene live until all three stages end.
        if painter.render(&wide, &images, view(WIDTH, 0.))? != top {
            return Err("top frame changed".into());
        }
        let (scrolled, scroll) = measure(|| painter.render(&wide, &images, view(WIDTH, offset)));
        let scrolled = scrolled?;
        let (next, reflow) = measure(|| layout(&painter, NARROW));
        let (resized, paint) = measure(|| painter.render(&next, &images, view(NARROW, offset)));
        if next != narrow || scrolled != down || resized? != small {
            return Err("retained replay diverged".into());
        }
        rows.push([scroll, reflow, paint]);
    }
    println!(
        "# case={name} nodes={} html={} assets={} offset={offset} derived_visits={visits} wide_items={} narrow_items={}",
        fixture.nodes,
        fixture.html.len(),
        fixture.resource_bytes(),
        wide.items.len(),
        narrow.items.len()
    );
    Ok(rows)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [name] = args.as_slice() else {
        return Err("expected one fixture name".into());
    };
    for (i, [scroll, layout, paint]) in run(name, WARM + SAMPLES)?.into_iter().enumerate() {
        let (phase, index) = if i < WARM {
            ("warm", i + 1)
        } else {
            ("sample", i + 1 - WARM)
        };
        println!(
            "{name},{phase},{index},{},{},{},{},{},{}",
            scroll.calls, scroll.bytes, layout.calls, layout.bytes, paint.calls, paint.bytes
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_stages_include_their_own_frame_or_scene_requests() {
        for [scroll, layout, paint] in run("guide", 4).unwrap() {
            assert!(scroll.calls > 0 && scroll.bytes >= WIDTH * HEIGHT * 4);
            assert!(layout.calls > 0 && layout.bytes > 0);
            assert!(paint.calls > 0 && paint.bytes >= NARROW * HEIGHT * 4);
        }
    }

    #[test]
    fn only_compiled_cases_are_available() {
        assert!(run("100001", 1).is_err());
    }
}

#[cfg(test)]
#[test]
fn attribute_word_matching_never_copies_the_dom_value() {
    let sample = |n| {
        let source = format!(
            "<style>[data-tags~=SAVE i]{{background:red}}</style>\
            <a data-tags='{}save'></a>",
            "draft ".repeat(n)
        );
        let doc = html::parse([source.as_bytes()], None).unwrap();
        // Only the number of tokens before the match changes. Any copy to
        // fold case or collect words would increase the measured requests.
        let (styles, counts) = measure(|| css::compute(&doc, &|_| None));
        assert_eq!(
            styles
                .values()
                .filter(|s| s.background == 0xff0000ff)
                .count(),
            1
        );
        counts
    };
    assert_eq!(sample(1), sample(8192));
}

#[cfg(test)]
mod structural;
