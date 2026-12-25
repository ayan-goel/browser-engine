use super::{Fixture, fixtures};
use engine::layout::{Paint, Scene};
use engine::paint::{Painter, View};
use engine::{css, html, styled};
use std::time::Instant;

const VIEW: View = View {
    width: 1024,
    height: 480,
    scale: 1.,
    scroll: 0.,
    focus: None,
};

pub const STAGES: [&str; 8] = [
    "html", "css", "images", "fonts", "layout", "paint", "frame", "resize",
];

pub struct Sample {
    pub ns: [u128; STAGES.len()],
    pub items: usize,
    pub resize_nodes: usize,
    pub height: f64,
    pub narrow_height: f64,
}

pub fn measure(
    fixture: &Fixture,
    reference: &mut Option<Vec<u8>>,
) -> Result<Sample, Box<dyn std::error::Error>> {
    // Each sample owns a fresh document, decoded images and mask cache.
    // Take adjacent timestamps so stages partition the bytes-to-RGBA time.
    let start = Instant::now();
    let doc = html::parse([fixture.html.as_bytes()], None)?;
    let parsed = Instant::now();
    let styles = css::compute(&doc, &|href| fixture.sheet(href));
    let styled = Instant::now();
    let images = fixture.images()?;
    let decoded = Instant::now();
    let mut painter = Painter::new()?;
    let ready = Instant::now();
    let layout = |width, painter: &Painter| {
        styled::with_images(&doc, &styles, width, &painter.line_measure(), &|id| {
            fixtures::picture(&doc, &images, id)
        })
    };
    let scene = layout(VIEW.width as f64, &painter);
    let laid_out = Instant::now();
    let pixels = painter.render(&scene, &images, VIEW)?;
    let frame = Instant::now();
    // A resize reuses document assets while the prior frame is still live.
    let narrow = layout(320., &painter);
    let resized = Instant::now();

    // Check after both intervals so a full tree walk and byte comparison
    // cannot masquerade as costs of painting or reflow.
    if fixtures::nodes(&doc, |_| true) != fixture.nodes || styles.len() != fixture.elements {
        return Err("unexpected tree or computed style count".into());
    }
    // Derive the full-reflow traversal from the tree, including the
    // hidden nodes where layout stops. This is not an engine counter.
    let resize_nodes = fixtures::nodes(&doc, |id| {
        !styles
            .get(&id)
            .is_some_and(|s| s.display == css::Display::None)
    });
    check_scene(fixture, &scene)?;
    check_scene(fixture, &narrow)?;
    if fixture.rows.is_none() && narrow.height <= scene.height {
        return Err("narrow fixture did not wrap".into());
    }
    if pixels.len() != VIEW.width * VIEW.height * 4
        || !pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| *p == [0, 0, 0, 255] || *p == [32, 59, 64, 255])
    {
        return Err("missing text ink or incorrect frame size".into());
    }
    if fixture.rows.is_some() && pixels[..4] != [204, 221, 255, 255] {
        return Err("missing synthetic row background".into());
    }
    if fixture.color && pixels[(64 * VIEW.width + 80) * 4..][..4] != [23, 78, 86, 255] {
        return Err("missing linked header background".into());
    }
    if let Some(first) = reference {
        if pixels != *first {
            return Err("frame differs from first iteration".into());
        }
    } else {
        *reference = Some(pixels);
    }

    Ok(Sample {
        ns: [
            parsed - start,
            styled - parsed,
            decoded - styled,
            ready - decoded,
            laid_out - ready,
            frame - laid_out,
            frame - start,
            resized - frame,
        ]
        .map(|d| d.as_nanos()),
        items: scene.items.len(),
        resize_nodes,
        height: scene.height,
        narrow_height: narrow.height,
    })
}

fn check_scene(fixture: &Fixture, scene: &Scene) -> Result<(), &'static str> {
    if scene.links.len() != fixture.links || scene.runs.is_empty() || !scene.height.is_finite() {
        return Err("missing text, invalid geometry or wrong link count");
    }
    if let Some(rows) = fixture.rows {
        if scene.runs.len() != rows
            || scene.items.len() != 2 * rows
            || scene.height != (20 * rows) as f64
        {
            return Err("wrong synthetic row count or geometry");
        }
    } else if fixture.color {
        let images = scene
            .items
            .iter()
            .filter(|item| matches!(item.paint, Paint::Image { .. }));
        if images.count() != 3
            || !scene
                .runs
                .iter()
                .any(|r| r.text.contains("A missing swatch"))
        {
            return Err("missing image or alternative text");
        }
    }
    Ok(())
}
