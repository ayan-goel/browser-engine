use super::*;
pub(super) type Measure<'a> = &'a dyn Fn(&str, Font) -> f64;

pub(super) struct Flow<'a> {
    pub(super) block: Block,
    pub(super) scene: Scene,
    pub(super) atomic: atomic::State,
    pub(super) measure: Measure<'a>,
}

impl<'a> Flow<'a> {
    pub(super) fn new(block: Block, measure: Measure<'a>) -> Self {
        Self {
            block,
            measure,
            scene: Scene::default(),
            atomic: Default::default(),
        }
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
    let mut flow = Flow::new(Block::viewport(width), measure);
    let root = Computed::default();
    let trimmed = trim::TextRanges::collect(doc, styles);
    let plan = run_in::Plan::collect(doc, styles, &root, &trimmed, &mut flow.scene);
    // Tables already own both width probes. Only flow roots need an
    // additional intrinsic pass over the document and each cell.
    let has_atoms = plan.is_some() && styles.values().any(|s| s.display.is_atomic_flow());
    let input = Input {
        has_atoms,
        doc,
        styles,
        measure,
        picture,
        root: &root,
        trimmed,
        plan,
    };
    let mut sizes = atomic::Sizes::default();
    let tables = table::Tables::prepare(&input, &mut sizes);
    let pending = || vec![Visit::Enter(doc.root(), &root, None, 0)];
    // Cells have already measured their descendants. Treat a nested grid
    // as one box during the document's intrinsic pass.
    if has_atoms
        && styles
            .values()
            .any(|s| s.display.is_atomic_flow() && s.width() == Length::Auto)
    {
        let mut probe = Flow::new(Block::viewport(0.), measure);
        probe.atomic.probe = Some(Default::default());
        walk(&input, probe, &tables, &mut sizes, &root, pending(), None);
    }
    let (mut flow, _) = walk(&input, flow, &tables, &mut sizes, &root, pending(), None);
    flow.block.gap();
    flow.scene.height = flow.scene.height.max(flow.block.y);
    links::compact_links(&mut flow.scene);
    flow.scene
}

pub(super) struct Input<'a> {
    pub(super) has_atoms: bool,
    pub(super) doc: &'a Document,
    pub(super) styles: &'a HashMap<NodeId, Computed>,
    pub(super) root: &'a Computed,
    pub(super) measure: Measure<'a>,
    pub(super) picture: &'a dyn Fn(NodeId) -> Option<Picture>,
    pub(super) trimmed: trim::TextRanges,
    pub(super) plan: Option<run_in::Plan<'a>>,
}
