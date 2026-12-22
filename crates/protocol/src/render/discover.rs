use crate::{Discovery, Error, Operation, Phase, References, Resource};
use engine::{
    css::{self, Display},
    html::{self, NodeKind},
};
use std::{
    cell::RefCell,
    io::{Read, Write},
};

pub(super) fn serve(
    id: Operation,
    phase: Phase,
    input: impl Read,
    output: impl Write,
) -> Result<(), Error> {
    let packet = Discovery::read(input, id, phase)?.request;
    let doc = html::parse([packet.html.as_slice()], None).map_err(|_| Error::Malformed)?;
    let names = RefCell::new(References::default());
    let record = |name: &str| -> Result<(), Error> {
        let mut list = names.borrow_mut();
        if References::eligible(name) && !list.names.iter().any(|entry| entry == name) {
            list.add(name)?;
        }
        Ok(())
    };
    let remaining = std::cell::Cell::new(Some(64 * 1024usize));
    let styles = css::compute(&doc, &|name| {
        if phase == Phase::Sheets {
            if record(name).is_err() {
                remaining.set(None);
            }
            return None;
        }
        let Resource::Sheet(css) = packet.resources.get(name)? else {
            return None;
        };
        remaining.set(remaining.get()?.checked_sub(css.len()));
        remaining.get().map(|_| css.as_str())
    });
    remaining.get().ok_or(Error::Limit)?;
    let mut stack = vec![(doc.root(), true)];
    while let Some((id, parent_visible)) = stack.pop() {
        let node = doc.get(id).ok_or(Error::Malformed)?;
        let visible = parent_visible && styles.get(&id).is_none_or(|s| s.display != Display::None);
        if let NodeKind::Element { name, attributes } = &node.kind {
            // Even a hidden policy directive can change resource authority.
            // Until these directives are implemented reject the entire scan.
            if name == "base" || name == "meta" && attributes.contains_key("http-equiv") {
                return Err(Error::Unauthorized);
            }
            if phase == Phase::Images
                && visible
                && name == "img"
                && let Some(src) = attributes.get("src")
            {
                record(src)?;
            }
        }
        stack.extend(node.children.iter().rev().map(|child| (*child, visible)));
    }
    names.into_inner().write(output, id, phase)
}
