use super::*;
use picture::Shown;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
enum Content<'a> {
    // Separate tags mark quirks images that need no surrounding text
    // line. A flag beside the picture would widen every inline span.
    Decoded(Picture),
    BareDecoded(Picture),
    Blank(NodeId),
    BareBlank(NodeId),
    Control(form::Face<'a>),
    Alternative(&'a str),
    BareAlternative(&'a str),
}

#[derive(Clone, Copy)]
pub(super) struct Replacement<'a> {
    edge: InlineBox<'a>,
    width: f64,
    height: f64,
    content: Content<'a>,
}

impl<'a> Replacement<'a> {
    pub fn resolve(
        edge: InlineBox<'a>,
        attrs: &'a BTreeMap<String, String>,
        image: Option<Graphic>,
        quirks: bool,
        flow: &Flow<'_>,
        phase: Phase,
    ) -> Option<Self> {
        let (width, height, content) = if let Some(image) = image {
            let (w, h) = image.size(edge.style, &flow.block, phase);
            let content = match image.shown {
                Shown::Picture(picture) if image.bare => Content::BareDecoded(picture),
                Shown::Picture(picture) => Content::Decoded(picture),
                Shown::Blank(node) if image.bare => Content::BareBlank(node),
                Shown::Blank(node) => Content::Blank(node),
            };
            (w, h, content)
        } else {
            let declared = picture::reserved(&flow.block, edge.style, attrs, phase);
            let text = attrs.get("alt").map_or("", String::as_str);
            let (w, h) = match declared {
                // With no dimensions to reserve, alt text can wrap with the
                // surrounding text. A single known side needs a local estimate.
                (None, None) => return None,
                (Some(w), Some(h)) => (w, h),
                (w, h) => {
                    let wide = phase.width_range(edge.style, flow.block.width);
                    let room = flow.block.width.min(wide.max);
                    let mut local = Flow {
                        block: Block::viewport(w.unwrap_or(room)),
                        scene: Scene::default(),
                        floats: None,
                        atomic: Default::default(),
                        measure: flow.measure,
                    };
                    // Reserve the unshifted width including tabs. Aligned run
                    // positions would feed the tentative width back into sizing.
                    let widest = alternative(&mut local, edge, text);
                    let natural = (w.unwrap_or(widest), h.unwrap_or(local.block.y));
                    phase.fit(edge.style, &flow.block, natural)
                }
            };
            let content = if quirks {
                Content::BareAlternative(text)
            } else {
                Content::Alternative(text)
            };
            (w, h, content)
        };
        Some(Self {
            edge,
            width: phase.replaced(edge.style, width),
            height,
            content,
        })
    }

    pub fn control(
        edge: InlineBox<'a>,
        face: form::Face<'a>,
        flow: &Flow<'_>,
        phase: Phase,
    ) -> Self {
        let (width, height) = face.size(edge.style, flow, phase);
        Self {
            edge,
            width,
            height,
            content: Content::Control(face),
        }
    }

    pub fn width(self) -> f64 {
        self.edge.left() + self.width + self.edge.right()
    }

    /// The unbreakable contribution to a measured line.
    pub fn minimum(self) -> f64 {
        let content = limits::replaced_minimum(self.edge.style, self.width);
        self.edge.left() + content + self.edge.right()
    }

    /// Quirk: whether a line may be only as tall as this graphic.
    pub fn bare(self) -> bool {
        matches!(
            self.content,
            Content::BareDecoded(_) | Content::BareBlank(_) | Content::BareAlternative(_)
        ) && !self.atomic()
    }

    /// The place of this box on a line whose text uses `font`.
    pub fn metrics(self, font: Font) -> seat::Metrics {
        let total = self.height();
        // A picture stands on the baseline. A control shares its label's.
        let descent = match self.content {
            Content::Control(face) => {
                let own = face.descent(self.edge.style, self.height);
                let inside = own.map_or(0., |own| own + self.edge.inset().bottom);
                inside + self.edge.margin().bottom
            }
            _ => 0.,
        };
        seat::Metrics::new(total - descent, descent).aligned(self.edge.style, font)
    }

    pub fn atomic(self) -> bool {
        self.edge.style.display.is_atomic()
    }

    pub fn height(self) -> f64 {
        let margin = self.edge.margin();
        let inset = self.edge.inset();
        self.height + margin.top + margin.bottom + inset.top + inset.bottom
    }

    pub fn place(self, flow: &mut Flow<'_>, x: f64, line_height: f64) {
        let edge = self.edge;
        let inset = edge.inset();
        let margin = edge.margin();
        let outer_height = self.height + inset.top + inset.bottom;
        let rect = Rect {
            x: x + margin.left,
            y: flow.block.y + line_height - margin.bottom - outer_height,
            width: self.width + inset.left + inset.right,
            height: outer_height,
        };
        let bounds = Rect {
            x: rect.x + inset.left,
            y: rect.y + inset.top,
            width: self.width,
            height: self.height,
        };
        let scene = &mut flow.scene;
        edge.locate(scene, rect.y);
        let first = scene.items.len();
        let decorate = if matches!(self.content, Content::Control(_)) {
            boxes::paint_edges
        } else {
            boxes::decorate
        };
        decorate(
            scene,
            first,
            rect,
            edge.style,
            edge.style.border_width,
            edge.link,
        );
        scene.height = scene.height.max(rect.y + rect.height);
        match self.content {
            Content::Control(face) => face.paint(flow, bounds, edge),
            Content::Decoded(_)
            | Content::BareDecoded(_)
            | Content::Blank(_)
            | Content::BareBlank(_) => {
                if bounds.width > 0. && bounds.height > 0. && !edge.style.hidden() {
                    scene.items.push(Item {
                        bounds,
                        clip: None,
                        link: edge.link,
                        paint: match self.content {
                            Content::Decoded(picture) | Content::BareDecoded(picture) => {
                                Shown::Picture(picture)
                            }
                            Content::Blank(node) | Content::BareBlank(node) => Shown::Blank(node),
                            _ => unreachable!("the outer match selected a graphic"),
                        }
                        .paint(edge.style, bounds),
                    });
                }
            }
            Content::Alternative(text) | Content::BareAlternative(text) => {
                // Preserve linked space without publishing a fictitious
                // image handle. Alt text can overflow a fixed-height box.
                if !edge.style.hidden() {
                    boxes::fill(scene, bounds, 0, edge.link);
                }
                let mut child = Block::viewport(bounds.width);
                child.x = bounds.x;
                child.y = bounds.y;
                let parent = std::mem::replace(&mut flow.block, child);
                // The replacement has already cleared the outer floats.
                // Its own alt text starts at the image content edge.
                let outer = flow.floats.take();
                alternative(flow, edge, text);
                flow.floats = outer;
                flow.scene.height = flow.scene.height.max(flow.block.y);
                flow.block = parent;
            }
        }
        group::close(&mut flow.scene, first, edge.style);
    }
}

fn alternative(flow: &mut Flow<'_>, edge: InlineBox<'_>, text: &str) -> f64 {
    let mut lines = Lines::for_block(edge.style);
    lines.text(
        text,
        Inline::new(edge.style, edge.link),
        edge.style.white_space(),
        flow,
    );
    lines.finish(flow, None);
    lines.widest
}
