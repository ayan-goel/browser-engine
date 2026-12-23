use super::*;
pub(super) type Measure<'a> = &'a dyn Fn(&str, Font) -> f64;

pub(super) struct Flow<'a> {
    pub(super) block: Block,
    pub(super) scene: Scene,
    pub(super) measure: Measure<'a>,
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
    let mut flow = Flow {
        block: Block::viewport(width),
        scene: Scene::default(),
        measure,
    };
    let root = Computed::default();
    let trimmed = trim::TextRanges::collect(doc, styles);
    let plan = run_in::Plan::collect(doc, styles, &root, &trimmed, &mut flow.scene);
    let input = Input {
        doc,
        styles,
        measure,
        picture,
        root: &root,
        trimmed,
        plan,
    };
    let tables = table::Tables::prepare(&input);
    let pending = vec![Visit::Enter(doc.root(), &root, None, 0)];
    let (mut flow, _) = walk(&input, flow, &tables, &root, pending, None);
    flow.block.gap();
    flow.scene.height = flow.scene.height.max(flow.block.y);
    links::compact_links(&mut flow.scene);
    flow.scene
}

pub(super) struct Input<'a> {
    pub(super) doc: &'a Document,
    pub(super) styles: &'a HashMap<NodeId, Computed>,
    pub(super) root: &'a Computed,
    pub(super) measure: Measure<'a>,
    pub(super) picture: &'a dyn Fn(NodeId) -> Option<Picture>,
    pub(super) trimmed: trim::TextRanges,
    pub(super) plan: Option<run_in::Plan<'a>>,
}
