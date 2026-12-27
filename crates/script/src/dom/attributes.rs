use super::{Shared, edited};
use engine::html::NodeKind;
use rquickjs::{Ctx, Exception, Function, IntoJs, Object, Result};

pub(super) fn bind<'js>(ctx: &Ctx<'js>, api: &Object<'js>, shared: Shared) -> Result<()> {
    let state = shared.clone();
    api.set(
        "get",
        Function::new(
            ctx.clone(),
            move |ctx: Ctx<'js>, index: usize, name: Option<String>| {
                let dom = state.borrow();
                let id = dom
                    .resolve(index)
                    .ok_or_else(|| Exception::throw_type(&ctx, "invalid element"))?;
                if let Some(key) = name {
                    return dom.attr(id, &key.to_ascii_lowercase()).into_js(&ctx);
                }
                // Only the private dataset enumerator omits the attribute name.
                let Some(NodeKind::Element { attributes, .. }) =
                    dom.document.get(id).map(|n| &n.kind)
                else {
                    return Err(Exception::throw_type(&ctx, "invalid element"));
                };
                attributes
                    .keys()
                    .filter_map(|key| key.strip_prefix("data-"))
                    .collect::<Vec<_>>()
                    .into_js(&ctx)
            },
        )?,
    )?;
    let state = shared.clone();
    api.set(
        "toggle",
        Function::new(
            ctx.clone(),
            move |ctx: Ctx<'_>, index: usize, name: String, force: Option<bool>| {
                let mut dom = state.borrow_mut();
                let id = dom
                    .resolve(index)
                    .ok_or_else(|| Exception::throw_type(&ctx, "invalid element"))?;
                let result = dom.document.toggle_attribute(id, &name, force);
                drop(dom);
                edited(&ctx, result)
            },
        )?,
    )?;
    api.set(
        "set",
        Function::new(
            ctx.clone(),
            move |ctx: Ctx<'_>, index: usize, name: String, value: Option<String>| {
                let mut dom = shared.borrow_mut();
                let id = dom
                    .resolve(index)
                    .ok_or_else(|| Exception::throw_type(&ctx, "invalid element"))?;
                let result = match value {
                    Some(value) => dom.document.set_attribute(id, &name, &value),
                    None => dom.document.remove_attribute(id, &name),
                };
                drop(dom);
                edited(&ctx, result)
            },
        )?,
    )?;
    Ok(())
}
