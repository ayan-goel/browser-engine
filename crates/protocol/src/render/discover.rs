use super::{
    offers,
    pictures::{Fit, source},
    sheets::Sheets,
    weight,
};
use crate::{
    Discovery, Error, Failure, Grammar, Operation, PageFrame, PageScan, Phase, References, Resource,
};
use engine::{
    css::{self, Display},
    html::NodeKind,
    map::HashSet,
};
use resources::Subresource;
use std::{
    borrow::Cow,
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
        (packet.width.into(), packet.height.into()),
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
        (packet.window.width.into(), packet.window.height.into()),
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
    view: (f64, f64),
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
    let fit = preamble
        .is_some()
        .then(|| Fit::new(view, weight::page(&doc, html.len(), resources)));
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
            && !resources.contains_key(&name)
            && preamble
                .as_ref()
                .is_none_or(|page| page.permits(kind, &name))
        {
            list.add(grammar, &name)?;
        }
        Ok(())
    };
    if phase == Phase::Sheets {
        let sheets = preamble
            .as_ref()
            .map(|page| Sheets::new(grammar, resources, Some(page)));
        // Which sheets apply depends on the document, the window and, for
        // the ones that others import, the sheets fetched so far.
        let sheets = sheets.as_ref();
        let known = |name: &str| sheets.and_then(|sheets| sheets.get(name));
        let linked: &dyn Fn(&str) -> Option<_> = &known;
        for reference in css::sheet_references(&doc, policy, view, sheets.map(|_| linked)) {
            record(reference)?;
        }
        return Ok(names.into_inner());
    }
    let sheets = Sheets::new(grammar, resources, preamble.as_ref());
    // The image scan must see the same window as its raster. A mismatched
    // breakpoint can request a hidden resource instead.
    let styles = css::compute_for_view(&doc, &|name| sheets.get(name), policy, view);
    if !sheets.complete() {
        return Err(Error::Limit);
    }
    let mut stack = vec![(doc.root(), true)];
    let mut shown = HashSet::default();
    while let Some((id, parent_visible)) = stack.pop() {
        let node = doc.get(id).ok_or(Error::Malformed)?;
        let visible = parent_visible && styles.get(&id).is_none_or(|s| s.display != Display::None);
        if let NodeKind::Element { name, attributes } = &node.kind {
            if visible && name == "img" {
                let offers = match fit {
                    Some(_) => offers::of(&doc, id, attributes, view)[0].clone(),
                    None => vec![Cow::Borrowed(attributes)],
                };
                if let Some(src) = offers.iter().find_map(|offer| source(offer, fit)) {
                    record(src)?;
                }
            }
        }
        if visible
            && preamble.is_some()
            && let Some(style) = styles.get(&id)
        {
            shown.insert(id);
            for name in style.picture_references() {
                record(name)?;
            }
        }
        // Nothing inside a drawing loads. It can only use its own parts.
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
    if preamble.is_some() {
        // Generated boxes come last, in the order of the document.
        let mut boxes: Vec<_> = styles
            .iter()
            .filter(|(_, style)| style.owner().is_some_and(|owner| shown.contains(&owner)))
            .collect();
        boxes.sort_unstable_by_key(|(id, _)| **id);
        for name in boxes
            .iter()
            .flat_map(|(_, style)| style.picture_references())
        {
            record(name)?;
        }
    }
    Ok(names.into_inner())
}
