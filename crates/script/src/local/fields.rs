//! Text field values for a picked document. Unlike the compiled fixtures,
//! an edit writes the attribute so the next frame shows it.
use crate::dom::{Dom, Shared};
use engine::html::NodeId;
use rquickjs::{Ctx, Function, Object, Persistent, Result};

/// The private binding object, held only until setup has read it.
pub struct Handles(pub Persistent<Object<'static>>);

#[derive(Default)]
pub struct Offline(Option<Handles>);

/// INVARIANT: take this before any page script. A handle left in the
/// document would keep the VM's own closures alive in a cycle.
pub fn take(shared: &Shared) -> Option<Handles> {
    shared.borrow_mut().offline.0.take()
}

fn text_field(dom: &Dom, id: NodeId) -> bool {
    dom.tag(id) == Some("input")
        && dom
            .attr(id, "type")
            .is_none_or(|kind| kind.is_empty() || kind.eq_ignore_ascii_case("text"))
}

/// Only an enabled field that is still in the page accepts typing.
pub fn editable(dom: &Dom, id: NodeId) -> bool {
    let mut top = id;
    while let Some(parent) = dom.document.get(top).and_then(|node| node.parent) {
        top = parent;
    }
    top == dom.document.root()
        && text_field(dom, id)
        && dom.attr(id, "disabled").is_none()
        && dom.attr(id, "readonly").is_none()
}

pub fn bind<'js>(ctx: &Ctx<'js>, api: &Object<'js>, shared: Shared) -> Result<()> {
    shared.borrow_mut().offline.0 = Some(Handles(Persistent::save(ctx, api.clone())));
    let state = shared.clone();
    api.set(
        "value",
        Function::new(ctx.clone(), move |index: usize| {
            let dom = state.borrow();
            let id = dom.resolve(index)?;
            text_field(&dom, id).then(|| dom.attr(id, "value").unwrap_or_default().to_owned())
        })?,
    )?;
    api.set(
        "edit",
        Function::new(ctx.clone(), move |index: usize, mut text: String| {
            let mut dom = shared.borrow_mut();
            let id = dom.resolve(index)?;
            if !text_field(&dom, id) {
                return None;
            }
            text.retain(|ch| !matches!(ch, '\r' | '\n'));
            // The document's cumulative edit ledger bounds these strings.
            dom.document.set_attribute(id, "value", &text).ok()?;
            Some(true)
        })?,
    )
}
