#[cfg(any(target_arch = "wasm32", test))]
pub(super) mod admission;
mod regions;

use super::{
    offers,
    pictures::{Fit, Pictures},
    sheets::Sheets,
    weight,
};
use crate::{
    Error, Failure, Grammar, Operation, PageFrame, PageRequest, RasterFrame, RasterRequest,
    Resource, Scale, Window,
};
use engine::css;
use engine::html::{Document, NodeId, NodeKind};
use engine::image::Images;
use engine::layout::Scene;
use engine::map::HashMap;
use engine::paint::{Painter, View};
use engine::styled::{self, Picture};
use engine::svg::{Inherited, Library};
use std::cell::RefCell;
use std::collections::{BTreeMap, hash_map::Entry};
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
    let height = f64::from(scale.columns(window.height));
    let view = (width, height);
    let mut styles = css::compute_for_view(&doc, &|name| sheets.get(name), policy, view);
    if !sheets.complete() {
        return Err(Failure::Layout);
    }

    let mut painter = Painter::new().map_err(|_| Failure::Layout)?;
    let mut images = Images::default();
    let weight = if page {
        weight::page(&doc, html.len(), resources)
    } else {
        0
    };
    let mut pictures = Pictures::new(resources, preamble.as_ref(), weight);
    if page {
        css::attach(&mut styles, &mut images, &mut |images, name| {
            pictures.load(images, name)
        });
    }
    let styles = styles;
    // Layout asks synchronously for visible images only.
    let store = RefCell::new((images, pictures));
    let library = std::cell::OnceCell::new();
    let drawn = RefCell::new(HashMap::default());
    let picture = |id: NodeId| {
        let NodeKind::Element { name, attributes } = &doc.get(id)?.kind else {
            return None;
        };
        let (images, pictures) = &mut *store.borrow_mut();
        let index = if name == "svg" {
            if !page {
                return None;
            }
            // A box that is laid out again asks for its drawing again.
            match drawn.borrow_mut().entry(id) {
                Entry::Occupied(entry) => *entry.get(),
                Entry::Vacant(entry) => {
                    let library = library.get_or_init(|| Library::new(&doc));
                    let ink = |id: NodeId| styles.get(&id)?.ink();
                    let color = styles.get(&id).map(|style| style.color);
                    let drawing = library.drawing(id, Inherited { color }, &ink)?;
                    *entry.insert(images.insert_drawing(drawing)?)
                }
            }
        } else {
            let fit = page.then(|| Fit::new(view, weight));
            if name == "img" && page {
                let offers = offers::of(&doc, id, attributes, view);
                let mut offers = offers.iter().flatten();
                offers.find_map(|offer| pictures.element(images, offer, fit))?
            } else {
                pictures.element(images, attributes, fit)?
            }
        };
        let (width, height) = images.size(index)?;
        let whole = |n: f64| n.round().clamp(1., 16_384.) as u32;
        Some(Picture {
            index,
            width: whole(width),
            height: whole(height),
        })
    };
    let mut targets = if page && html.windows(5).any(|s| s.eq_ignore_ascii_case(b"<form")) {
        crate::search::controls(&doc)
    } else {
        HashMap::default()
    };
    if let Some(preamble) = &preamble {
        let sections = preamble.sections.iter();
        targets.extend(sections.map(|(id, place)| (*id, crate::section::section(*place))));
    }
    if page {
        for (id, press) in crate::press::marked(&doc) {
            targets.entry(id).or_insert(press);
        }
    }
    let mut scene = styled::with_targets(
        &doc,
        &styles,
        width,
        &painter.line_measure(),
        &picture,
        &targets,
    );
    let (mut images, mut pictures) = store.into_inner();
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
    if page {
        let top = f64::from(window.offset) / scale.factor();
        let rows = top..top + f64::from(window.height) / scale.factor();
        let wanted = images.visible(&scene, rows);
        pictures.reveal(&mut images, &wanted);
    }
    let rgba = painter
        .render_window(&scene, &images, view, window.offset as usize)
        .map_err(|_| Failure::Layout)?;
    // Clicks report the same spelling as the scans.
    if let Some(preamble) = &preamble {
        for link in &mut scene.links {
            if !link.starts_with('\u{1f}') {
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
