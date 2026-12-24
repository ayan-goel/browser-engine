use super::*;
use crate::css::Flex;

pub(in crate::styled) fn collect<'a>(
    children: &[Entry<'a>],
    parent: &Flex,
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
        let mut declared = None;
        let mut align = parent.items;
        let mut replaced = false;
        let (mut wide, mut tall) = Default::default();
        let mut main = line::Flexible::new(0., 0., f64::INFINITY);
        let node = input.doc.get(entry.id).unwrap();
        if let NodeKind::Element { name, .. } = &node.kind {
            let style = &input.styles[&entry.id];
            if style.flex().own != Align::Auto {
                align = style.flex().own;
            }
            main.grow = style.flex().grow;
            main.shrink = style.flex().shrink;
            // A table already owns its wrapper and decoration. Schedule
            // it intact inside its allocated slot.
            if !style.display.is_table() {
                edge = Some(InlineBox {
                    style,
                    link: entry.link,
                    anchor: entry.anchor(input),
                    basis: if measuring { 0. } else { flow.block.width },
                });
                (declared, height) = flow.block.dimensions(style, Phase::Place);
                if !measuring {
                    wide = style.width_range(Some(flow.block.width));
                    tall = style.height_range(flow.block.width, flow.block.height);
                }
                replaced = name == "img" || form::Face::read(input.doc, node).is_some();
                if name == "img" {
                    image = sizes
                        .picture(entry.id, input.picture, measuring)
                        .filter(|p| p.width > 0 && p.height > 0);
                }
            }
        }
        let mut item = ItemBox {
            range,
            edge,
            image,
            main,
            column: parent.direction.vertical(),
            start: 0.,
            x: 0.,
            width: 0.,
            height,
            wide,
            tall,
            replaced,
            first: 0,
            align,
        };
        if !measuring {
            let content = sizes.boxes[&entry.id];
            if item.column {
                item.across(content, declared, &flow.block);
            } else {
                item.measure(content, &flow.block);
            }
        }
        items.push(item);
    }

    items
}
