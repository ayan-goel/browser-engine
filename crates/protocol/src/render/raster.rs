#[cfg(any(target_arch = "wasm32", test))]
mod admission;
mod regions;

use super::sheets::Sheets;
use crate::{
    Error, Failure, Grammar, Operation, PageFrame, PageRequest, RasterFrame, RasterRequest,
    Resource, Scale, Window,
};
use engine::css;
use engine::html::{Document, NodeKind};
use engine::image::Images;
use engine::layout::Scene;
use engine::paint::{Painter, View};
use engine::styled::{self, Picture};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};

pub(super) fn serve(id: Operation, input: impl Read, mut output: impl Write) -> Result<(), Error> {
    let request = RasterRequest::read(input, id)?;
    let window = Window {
        width: request.width,
        height: request.height,
        offset: 0,
    };
    let reply = render(
        &request.html,
        &request.resources,
        (window, Scale::ONE, None),
        Default::default(),
        false,
    )
    .and_then(|drawn| {
        Ok(RasterFrame {
            width: request.width,
            height: request.height,
            hits: regions::all(&drawn.scene, window)?,
            rgba: drawn.rgba,
        })
    });
    let failure = match reply {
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

pub(super) fn page(
    id: Operation,
    input: impl Read,
    mut output: impl Write,
    mode: super::Mode,
) -> Result<(), Error> {
    use super::Mode;
    let (packet, scale, left) = match mode {
        Mode::Page => (PageRequest::read(input, id)?, Scale::ONE, None),
        Mode::PageScaled | Mode::PagePanned => {
            PageRequest::read_position(input, id, matches!(mode, Mode::PagePanned))?
        }
        _ => return Err(Error::Unauthorized),
    };
    let window = packet.window;
    let reply = render(
        &packet.html,
        &packet.resources,
        (window, scale, left),
        packet.inline_policy(),
        true,
    )
    .and_then(|drawn| {
        Ok(PageFrame {
            pan: drawn.pan,
            window,
            content_height: (drawn.scene.height * scale.factor()).ceil() as u32,
            hits: regions::blocking(&drawn.scene, window, scale)?,
            title: drawn.title,
            rgba: drawn.rgba,
        })
    });
    let failure = match reply {
        Ok(frame) => match frame.write(&mut output, id) {
            Err(Error::Limit) => Failure::Layout,
            result => {
                result?;
                return Ok(output.flush()?);
            }
        },
        Err(reason) => reason,
    };
    PageFrame::write_failure(&mut output, id, &failure)?;
    Ok(output.flush()?)
}

struct Drawn {
    pan: Option<crate::Pan>,
    title: String,
    scene: Scene,
    rgba: Vec<u8>,
}

fn render(
    html: &[u8],
    resources: &BTreeMap<String, Resource>,
    (window, scale, left): (Window, Scale, Option<u32>),
    mut policy: css::InlinePolicy,
    page: bool,
) -> Result<Drawn, Failure> {
    let (doc, preamble) = if page {
        let (doc, preamble) = super::page_document(html)?;
        super::restrict(&mut policy, &preamble);
        (doc, Some(preamble))
    } else {
        (super::static_document(html)?, None)
    };
    let grammar = if page {
        Grammar::Page
    } else {
        Grammar::Fixture
    };
    let width = f64::from(scale.columns(window.width));
    let sheets = Sheets::new(grammar, resources, preamble.as_ref());
    // Each fresh band uses the full viewport width. The scroll offset
    // and slice height affect paint only, never media selection.
    let (styles, _) = css::compute_for_width(&doc, &|name| sheets.get(name), policy, width);
    if !sheets.complete() {
        return Err(Failure::Layout);
    }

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
        let src = match &preamble {
            Some(preamble) => preamble.name(src),
            None => src.to_owned(),
        };
        let Resource::Image(bytes) = resources.get(&src)? else {
            return None;
        };
        *decoded.entry(src).or_insert_with(|| {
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
    let targets = if page && html.windows(5).any(|s| s.eq_ignore_ascii_case(b"<form")) {
        crate::search::controls(&doc)
    } else {
        HashMap::new()
    };
    let mut scene = styled::with_targets(
        &doc,
        &styles,
        width,
        &painter.line_measure(),
        &|id| {
            let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
                return None;
            };
            lookup.borrow_mut()(attributes.get("src")?)
        },
        &targets,
    );
    // Transform only after layout so media queries and image selection
    // agree with both discovery passes, even past the original right edge.
    let pan = left.map(|requested| crate::Pan {
        requested,
        limit: scene.pan_horizontal(window.width, scale.factor(), requested),
    });
    let view = View {
        width: window.width.into(),
        height: window.height.into(),
        scale: scale.factor(),
        scroll: 0.,
        focus: None,
    };
    let rgba = painter
        .render_window(&scene, &images, view, window.offset as usize)
        .map_err(|_| Failure::Layout)?;
    // Clicks report the same spelling as the scans.
    if let Some(preamble) = &preamble {
        for link in &mut scene.links {
            if crate::search_target(link).is_none() {
                *link = preamble.name(link);
            }
        }
    }
    Ok(Drawn {
        pan,
        title: title(&doc),
        scene,
        rgba,
    })
}

/// The first title element in tree order, as the bundled reader chooses.
fn title(doc: &Document) -> String {
    let mut stack = vec![doc.root()];
    while let Some(node) = stack.pop().and_then(|id| doc.get(id)) {
        if matches!(&node.kind, NodeKind::Element { name, .. } if name == "title") {
            let text = node
                .children
                .iter()
                .filter_map(|id| match &doc.get(*id)?.kind {
                    NodeKind::Text(text) => Some(text.as_str()),
                    _ => None,
                });
            return crate::page::title::clean(text.flat_map(str::chars));
        }
        stack.extend(node.children.iter().rev());
    }
    String::new()
}
