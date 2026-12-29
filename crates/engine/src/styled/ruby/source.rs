use super::*;

enum Event<'a> {
    Open(NodeId, &'a Computed),
    Close,
    Text(&'a str),
}

pub(super) struct Source<'a> {
    events: Vec<Event<'a>>,
    style: &'a Computed,
}

impl<'a> Source<'a> {
    pub fn read(ctx: &Context<'a, '_>, root: NodeId, parent: &'a Computed) -> Option<Self> {
        let style = ctx.styles.get(&root).unwrap_or(parent);
        let mut events = Vec::new();
        let mut stack = vec![Some(root)];
        // The HTML depth bound also covers nested links and emphasis. Keep
        // their visits on the heap, including on the Wasm path.
        while let Some(next) = stack.pop() {
            let Some(id) = next else {
                events.push(Event::Close);
                continue;
            };
            let node = ctx.doc.get(id)?;
            match &node.kind {
                NodeKind::Element { name, .. } => {
                    let current = ctx.styles.get(&id)?;
                    if current.display == Display::None {
                        continue;
                    }
                    if (id != root
                        && !matches!(current.display, Display::Inline | Display::Contents))
                        || matches!(
                            name.as_str(),
                            "br" | "img" | "svg" | "iframe" | "ol" | "ul" | "input" | "button"
                        )
                        || current.white_space().preserves_breaks()
                    {
                        return None;
                    }
                    events.push(Event::Open(id, current));
                    stack.push(None);
                    stack.extend(node.children.iter().rev().copied().map(Some));
                }
                NodeKind::Text(text) => events.push(Event::Text(ctx.trimmed.visible(id, text))),
                _ => {}
            }
        }
        let source = Self { events, style };
        let visible = source.text().any(|b| !b.is_ascii_whitespace());
        visible.then_some(source)
    }

    pub fn text(&self) -> impl Iterator<Item = u8> + '_ {
        self.events.iter().flat_map(|event| match event {
            Event::Text(text) => text.bytes(),
            _ => "".bytes(),
        })
    }

    pub fn measure(
        self,
        ctx: &Context<'a, '_>,
        inherited: Option<usize>,
        flow: &mut Flow<'_>,
    ) -> Row<'a> {
        let mut lines = Lines::default();
        let mut current = self.style;
        let mut link = inherited;
        let mut parents = Vec::new();
        let mut height = current.font.size;
        let mut strut = current.line_height;
        for event in self.events {
            match event {
                Event::Open(id, style) => {
                    let NodeKind::Element { name, attributes } = &ctx.doc.get(id).unwrap().kind
                    else {
                        unreachable!("only confirmed elements have open events")
                    };
                    let (owner, anchor) =
                        links::bind(ctx.doc, id, name, attributes, ctx.plan, &mut flow.scene);
                    let edge = (style.display != Display::Contents)
                        .then(|| InlineBox::new(flow, style, owner.or(link), anchor))
                        .filter(|edge| edge.needed());
                    parents.push((current, link, edge));
                    link = owner.or(link);
                    current = style;
                    if let Some(edge) = edge {
                        lines.start(edge);
                        let inset = edge.inset();
                        height = height.max(style.font.size + 2. * inset.top.max(inset.bottom));
                    }
                }
                Event::Close => {
                    let (outer, owner, edge) = parents.pop().unwrap();
                    if let Some(edge) = edge {
                        lines.end(edge, flow);
                    }
                    current = outer;
                    link = owner;
                }
                Event::Text(text) => {
                    let mut inline = Inline::new(current, link);
                    // Measure ink rows in em boxes. Base line-height affects
                    // the host line, while annotation line-height is ignored.
                    strut = strut.max(current.line_height);
                    inline.line_height = current.font.size;
                    height = height.max(inline.line_height);
                    lines.text(text, inline, WhiteSpace::NoWrap, flow);
                }
            }
        }
        let spans = lines.into_row(flow.measure);
        let width = spans.iter().map(|s| s.width).sum();
        Row {
            spans,
            width,
            height,
            strut,
        }
    }
}
