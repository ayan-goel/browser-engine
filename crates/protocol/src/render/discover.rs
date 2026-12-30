use super::sheets::Sheets;
use crate::{
    Discovery, Error, Failure, Grammar, Operation, PageFrame, PageScan, Phase, References, Resource,
};
use engine::{
    css::{self, Display},
    html::NodeKind,
};
use resources::Subresource;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    io::{Read, Write},
};

pub(super) fn serve(
    id: Operation,
    phase: Phase,
    input: impl Read,
    output: impl Write,
) -> Result<(), Error> {
    let packet = Discovery::read(input, id, phase)?.request;
    references(
        Grammar::Fixture,
        &packet.html,
        &packet.resources,
        phase,
        Default::default(),
        packet.width,
    )?
    .write(output, id, phase)
}

pub(super) fn page(
    id: Operation,
    phase: Phase,
    input: impl Read,
    output: impl Write,
) -> Result<(), Error> {
    let packet = PageScan::read(input, id, phase)?.request;
    match references(
        Grammar::Page,
        &packet.html,
        &packet.resources,
        phase,
        packet.inline_policy(),
        packet.window.width,
    ) {
        Ok(names) => PageScan::write_names(&names, output, id, phase),
        // Unlike v3, name the reason. The coordinator can then show a page
        // that cannot be read differently from a renderer that crashed.
        Err(Error::Rejected(reason)) => PageFrame::write_failure(output, id, &reason),
        Err(_) => PageFrame::write_failure(output, id, &Failure::Layout),
    }
}

fn references(
    grammar: Grammar,
    html: &[u8],
    resources: &BTreeMap<String, Resource>,
    phase: Phase,
    mut policy: css::InlinePolicy,
    width: u16,
) -> Result<References, Error> {
    let (doc, preamble) = match grammar {
        Grammar::Fixture => {
            let doc = super::static_document(html).map_err(Error::Rejected)?;
            (doc, None)
        }
        Grammar::Page => {
            let (doc, preamble) = super::page_document(html).map_err(Error::Rejected)?;
            super::restrict(&mut policy, &preamble);
            (doc, Some(preamble))
        }
    };
    let names = RefCell::new(References::default());
    let kind = match phase {
        Phase::Sheets => Subresource::Style,
        Phase::Images => Subresource::Image,
    };
    let record = |reference: &str| -> Result<(), Error> {
        let mut list = names.borrow_mut();
        // A page keeps its first pictures and goes on without the rest. A
        // fixture cannot go on without a sheet, which could move anything.
        if list.full(grammar) && (preamble.is_some() || phase == Phase::Images) {
            return Ok(());
        }
        let name = match &preamble {
            Some(page) => page.name(reference),
            None => reference.into(),
        };
        if grammar.names_resource(&name)
            && !list.names.contains(&name)
            && preamble
                .as_ref()
                .is_none_or(|page| page.permits(kind, &name))
        {
            list.add(grammar, &name)?;
        }
        Ok(())
    };
    let sheets = Sheets::new(grammar, resources, preamble.as_ref());
    let failed = std::cell::Cell::new(false);
    // The image scan must use the same CSS width as its raster.
    // A mismatched breakpoint can request a hidden resource instead.
    let (styles, _) = css::compute_for_width(
        &doc,
        &|name| {
            if phase == Phase::Sheets {
                failed.set(failed.get() || record(name).is_err());
                return None;
            }
            sheets.get(name)
        },
        policy,
        width.into(),
    );
    if failed.get() || !sheets.complete() {
        return Err(Error::Limit);
    }
    let mut stack = vec![(doc.root(), true)];
    while let Some((id, parent_visible)) = stack.pop() {
        let node = doc.get(id).ok_or(Error::Malformed)?;
        let visible = parent_visible && styles.get(&id).is_none_or(|s| s.display != Display::None);
        if let NodeKind::Element { name, attributes } = &node.kind {
            if phase == Phase::Images
                && visible
                && name == "img"
                && let Some(src) = attributes.get("src")
            {
                record(src)?;
            }
        }
        // Nothing inside a drawing paints, so nothing there may load.
        if matches!(node.kind, NodeKind::Foreign { .. }) {
            continue;
        }
        // Columns admit no content. A column group's only boxes are columns,
        // so no descendant image can contribute to this styled frame.
        if styles
            .get(&id)
            .is_some_and(|s| matches!(s.display, Display::TableColumn | Display::TableColumnGroup))
        {
            continue;
        }
        stack.extend(node.children.iter().rev().map(|child| (*child, visible)));
    }
    Ok(names.into_inner())
}
