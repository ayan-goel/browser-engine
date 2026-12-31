use super::*;
use crate::html::Document;
pub(super) type Measure<'a> = &'a dyn Fn(&str, Font) -> f64;

pub(super) struct Flow<'a> {
    pub(super) block: Block,
    pub(super) scene: Scene,
    pub(super) floats: Option<Box<floats::Exclusions>>,
    pub(super) atomic: atomic::State,
    pub(super) measure: Measure<'a>,
}

impl<'a> Flow<'a> {
    pub(super) fn new(block: Block, measure: Measure<'a>) -> Self {
        Self {
            block,
            measure,
            scene: Scene::default(),
            floats: None,
            atomic: Default::default(),
        }
    }
}

#[derive(Default)]
struct Preflight {
    trim: bool,
    plan: bool,
    tables: bool,
    atoms: bool,
    document_probe: bool,
    generated: bool,
}

impl Preflight {
    // Ordinary pages rule out every optional pass. Read their large style
    // maps once per layout, keeping only flags even when roles overlap.
    fn inspect<'a>(styles: impl Iterator<Item = &'a Computed>) -> Self {
        let mut setup = Self::default();
        for style in styles {
            setup.trim |= style.white_space_trim() != crate::css::WhiteSpaceTrim::default();
            setup.plan |= style.positioned() || style.sticky() || style.relative();
            setup.generated |= style.generated().is_some();
            // A width that follows the content has to be measured first.
            if style.hug().is_some() {
                setup.plan = true;
                setup.document_probe = true;
            }
            let display = style.display;
            // Both layout modes need item minima even for a definite container.
            let tracks = display.is_grid() || display.is_flex();
            let measured = display.is_atomic_flow()
                || tracks
                || style.float() != Float::None && display.is_block();
            if display.is_run_in() || display.is_table() || measured {
                setup.plan = true;
                setup.tables |= display.is_table();
                // Tables already have both widths from the cell sizing pass.
                if measured {
                    setup.atoms = true;
                    setup.document_probe |= tracks || style.width() == Length::Auto;
                }
            }
        }
        setup
    }
}

pub fn layout(
    doc: &Document,
    styles: &HashMap<NodeId, Computed>,
    width: f64,
    measure: Measure<'_>,
) -> Scene {
    with_images(doc, styles, width, measure, &|_| None)
}

pub fn with_images(
    doc: &Document,
    styles: &HashMap<NodeId, Computed>,
    width: f64,
    measure: Measure<'_>,
    picture: &dyn Fn(NodeId) -> Option<Picture>,
) -> Scene {
    compose(doc, styles, width, measure, picture, None, None)
}

/// Requested positive displacement of the content origin in CSS pixels.
/// Each layout starts afresh and clamps the axes independently.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct ScrollOffset {
    pub x: f64,
    pub y: f64,
}

/// Only this document's ordinary scroll containers consult the map.
/// Nonfinite values, missing entries and negative offsets use zero.
pub fn with_scroll_offsets(
    doc: &Document,
    styles: &HashMap<NodeId, Computed>,
    width: f64,
    measure: Measure<'_>,
    picture: &dyn Fn(NodeId) -> Option<Picture>,
    offsets: &HashMap<NodeId, ScrollOffset>,
) -> Scene {
    compose(doc, styles, width, measure, picture, Some(offsets), None)
}

/// Page-only control targets follow the same clipping, wrapping and
/// occlusion rules as ordinary links. The caller interprets the metadata.
pub fn with_targets(
    doc: &Document,
    styles: &HashMap<NodeId, Computed>,
    width: f64,
    measure: Measure<'_>,
    picture: &dyn Fn(NodeId) -> Option<Picture>,
    targets: &HashMap<NodeId, String>,
) -> Scene {
    compose(doc, styles, width, measure, picture, None, Some(targets))
}

fn compose(
    doc: &Document,
    styles: &HashMap<NodeId, Computed>,
    width: f64,
    measure: Measure<'_>,
    picture: &dyn Fn(NodeId) -> Option<Picture>,
    offsets: Option<&HashMap<NodeId, ScrollOffset>>,
    targets: Option<&HashMap<NodeId, String>>,
) -> Scene {
    let mut flow = Flow::new(Block::viewport(width), measure);
    let root = Computed::default();
    let setup = Preflight::inspect(styles.values());
    // Only a page with generated boxes builds its longer child lists.
    let mut boxes = Vec::new();
    if setup.generated {
        boxes.extend(styles.iter().filter_map(|(&id, style)| {
            let source = style.generated()?;
            Some(Insertion {
                id,
                owner: source.owner,
                after: source.after,
                text: &source.text,
            })
        }));
    }
    let canvas = canvas::Source::find(doc, styles);
    let mut overlay = Overlay::new(doc, &mut boxes);
    overlay.targets = targets;
    let doc = &overlay;
    let trimmed = if setup.trim {
        trim::TextRanges::collect(doc, styles)
    } else {
        Default::default()
    };
    // Bind source owners after trimming and before any sizing traversal.
    let plan = setup
        .plan
        .then(|| run_in::Plan::collect(doc, styles, &root, &trimmed, &mut flow.scene));
    let input = Input {
        offsets,
        has_atoms: setup.atoms,
        doc,
        styles,
        canvas,
        measure,
        picture,
        root: &root,
        trimmed,
        plan,
    };
    let mut sizes = atomic::Sizes::default();
    let tables = if setup.tables {
        table::Tables::prepare(&input, &mut sizes)
    } else {
        Default::default()
    };
    let pending = || vec![Visit::Enter(doc.root(), &root, None, 0)];
    // Cells have already measured their descendants. Treat a nested table
    // as one box during the document's intrinsic pass.
    if setup.document_probe {
        let mut probe = Flow::new(Block::viewport(0.), measure);
        probe.atomic.probe = Some(Default::default());
        walk(&input, probe, &tables, &mut sizes, &root, pending(), None);
    }
    let (mut flow, _, layers) = walk(&input, flow, &tables, &mut sizes, &root, pending(), None);
    flow.block.gap();
    flow.scene.height = flow.scene.height.max(flow.block.y);
    if !layers.is_empty() || matches!(flow.scene.placement, crate::layout::Placement::Pending(_)) {
        position::place(&input, &tables, &mut sizes, &mut flow.scene, width, layers);
    }
    stack::clear(&mut flow.scene);
    links::compact_links(&mut flow.scene);
    if let Some(canvas) = input.canvas.finish(width, flow.scene.height) {
        flow.scene.placement.set_canvas(canvas);
    }
    flow.scene
}

pub(super) struct Input<'a> {
    pub(super) offsets: Option<&'a HashMap<NodeId, ScrollOffset>>,
    pub(super) has_atoms: bool,
    pub(super) doc: &'a Overlay<'a>,
    pub(super) styles: &'a HashMap<NodeId, Computed>,
    pub(super) canvas: canvas::Source,
    pub(super) root: &'a Computed,
    pub(super) measure: Measure<'a>,
    pub(super) picture: &'a dyn Fn(NodeId) -> Option<Picture>,
    pub(super) trimmed: trim::TextRanges,
    pub(super) plan: Option<run_in::Plan<'a>>,
}

#[cfg(test)]
mod tests;
