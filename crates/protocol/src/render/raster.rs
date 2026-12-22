#[cfg(any(target_arch = "wasm32", test))]
mod admission;

use crate::{
    Error, Failure, HitRegion, Operation, RasterFrame, RasterRequest, Resource, local_target,
};
use engine::css;
use engine::html::{self, NodeKind};
use engine::image::Images;
use engine::layout::Scene;
use engine::paint::{Painter, View};
use engine::styled::{self, Picture};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::{Read, Write};

pub(super) fn serve(id: Operation, input: impl Read, mut output: impl Write) -> Result<(), Error> {
    let request = RasterRequest::read(input, id)?;
    let failure = match render(request) {
        Ok(frame) => match frame.write(&mut output, id) {
            // Only a preflight limit leaves output untouched. Never append
            // another response if the underlying pipe failed mid-frame.
            Err(Error::Limit) => Failure::Layout,
            result => {
                result?;
                return Ok(output.flush()?);
            }
        },
        Err(reason) => reason,
    };
    RasterFrame::write_failure(&mut output, id, &failure)?;
    Ok(output.flush()?)
}

fn render(request: RasterRequest) -> Result<RasterFrame, Failure> {
    let doc = html::parse([request.html.as_slice()], None).map_err(|_| Failure::Document)?;
    // Repeated references can expand a small packet into many copies of
    // parsed rules. Stop supplying bytes on overflow and discard the cascade.
    let remaining = Cell::new(Some(64 * 1024_usize));
    let styles = css::compute(&doc, &|name| {
        let Resource::Sheet(css) = request.resources.get(name)? else {
            return None;
        };
        remaining.set(remaining.get()?.checked_sub(css.len()));
        remaining.get().map(|_| css.as_str())
    });
    remaining.get().ok_or(Failure::Layout)?;

    let mut painter = Painter::new().map_err(|_| Failure::Layout)?;
    let mut images = Images::default();
    let mut decoded = HashMap::new();
    // Only the import-free guest runs under Wasmi's fuel ceiling. The
    // native fixture worker still exercises the full image store.
    #[cfg(target_arch = "wasm32")]
    let mut admission = admission::Admission::default();
    // Layout asks synchronously for visible images only. Cache failures
    // as well as successes, so each name costs at most one decode.
    let lookup = RefCell::new(|src: &str| {
        let Resource::Image(bytes) = request.resources.get(src)? else {
            return None;
        };
        *decoded.entry(src.to_owned()).or_insert_with(|| {
            #[cfg(target_arch = "wasm32")]
            let index = admission.decode(&mut images, bytes)?;
            #[cfg(not(target_arch = "wasm32"))]
            let index = images.decode(bytes).ok()?;
            let image = images.get(index)?;
            Some(Picture {
                index,
                width: image.width,
                height: image.height,
            })
        })
    });
    let scene = styled::with_images(
        &doc,
        &styles,
        request.width.into(),
        &|text, font| painter.measure(text, font),
        &|id| {
            let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
                return None;
            };
            lookup.borrow_mut()(attributes.get("src")?)
        },
    );
    let view = View {
        width: request.width.into(),
        height: request.height.into(),
        scale: 1.,
        scroll: 0.,
        focus: None,
    };
    let rgba = painter
        .render(&scene, &images, view)
        .map_err(|_| Failure::Layout)?;
    Ok(RasterFrame {
        width: request.width,
        height: request.height,
        rgba,
        hits: regions(&scene, request.width, request.height)?,
    })
}

fn regions(scene: &Scene, width: u16, height: u16) -> Result<Vec<HitRegion>, Failure> {
    // Intersect the item clip first. Rounding each half-open edge this way
    // selects the same pixel centers as CPU paint, including at shared edges.
    let edge = |v: f64, limit: u16| (v - 0.5).ceil().clamp(0., f64::from(limit)) as u16;
    let mut hits = Vec::new();
    for item in &scene.items {
        let rect = item.visible();
        let left = edge(rect.x, width);
        let top = edge(rect.y, height);
        let right = edge(rect.x + rect.width, width);
        let bottom = edge(rect.y + rect.height, height);
        if left >= right || top >= bottom {
            continue;
        }
        if hits.len() == RasterFrame::MAX_HITS {
            return Err(Failure::Layout);
        }
        let target = item
            .link
            .and_then(|index| scene.links.get(index))
            .filter(|value| local_target(value))
            .cloned();
        hits.push(HitRegion {
            left,
            top,
            right,
            bottom,
            target,
        });
    }
    Ok(hits)
}
