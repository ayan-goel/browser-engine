use super::*;

pub(super) fn collect<'a>(
    children: &[Entry<'a>],
    input: &'a Input<'a>,
    flow: &Flow<'a>,
    sizes: &mut atomic::Sizes,
) -> Vec<ItemBox<'a>> {
    let mut items = Vec::new();
    let mut start = 0;
    let measuring = flow.atomic.probe.is_some();
    let text =
        |entry: &Entry<'a>| matches!(input.doc.get(entry.id).unwrap().kind, NodeKind::Text(_));
    for group in children.chunk_by(|a, b| text(a) && text(b)) {
        let range = start..start + group.len();
        start = range.end;
        // CSS Flexbox §4 drops an entire white-space-only anonymous
        // item, even when a contents wrapper preserves its spaces.
        if group
            .iter()
            .all(|entry| match &input.doc.get(entry.id).unwrap().kind {
                NodeKind::Text(s) => input
                    .trimmed
                    .visible(entry.id, s)
                    .bytes()
                    .all(|b| matches!(b, b' ' | b'\n' | b'\t')),
                _ => false,
            })
        {
            continue;
        }
        let entry = group[0];
        let mut image = None;
        let mut height = None;
        let mut edge = None;
        if let NodeKind::Element { name, attributes } = &input.doc.get(entry.id).unwrap().kind {
            let style = &input.styles[&entry.id];
            // A table already owns its wrapper and decoration. Schedule
            // it intact inside its allocated slot.
            if !style.display.is_table() {
                edge = Some(InlineBox {
                    style,
                    link: entry.link,
                    anchor: entry.anchor(input).map(String::as_str),
                    basis: if measuring { 0. } else { flow.block.width },
                });
                height = flow.block.dimensions(style).1;
                if name == "img" {
                    image = sizes
                        .picture(entry.id, input.picture, measuring)
                        .filter(|p| p.width > 0 && p.height > 0);
                    height = picture::declared(style, attributes, &flow.block).1;
                }
            }
        }
        let mut item = ItemBox {
            range,
            edge,
            image,
            widths: Widths::default(),
            x: 0.,
            width: 0.,
            height,
            first: 0,
        };
        if !measuring {
            item.widths = item.basis(sizes.boxes[&entry.id], &flow.block, false);
        }
        items.push(item);
    }

    items
}
