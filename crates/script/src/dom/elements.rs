use super::{Dom, Shared};
use rquickjs::{Ctx, Exception, Function, Object, Result};

fn by_id(dom: &mut Dom, key: &str) -> Option<usize> {
    let id = dom
        .walk(dom.document.root())
        .find(|id| dom.attr(*id, "id") == Some(key))?;
    Some(dom.register(id))
}

fn query(ctx: &Ctx<'_>, dom: &mut Dom, selector: &str) -> Result<Option<usize>> {
    let key = selector.strip_prefix('#');
    let name = key.unwrap_or(selector);
    // Never attach a listener to a partial match of an unsupported selector.
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphabetic()) {
        return Err(Exception::throw_syntax(ctx, "expected one tag or ID"));
    }
    if let Some(key) = key {
        return Ok(by_id(dom, key));
    }
    let id = dom.walk(dom.document.root()).find(|id| {
        dom.tag(*id)
            .is_some_and(|tag| tag.eq_ignore_ascii_case(name))
    });
    Ok(id.map(|id| dom.register(id)))
}

fn edge_child(dom: &mut Dom, index: usize, last: bool) -> Option<usize> {
    let parent = dom.document.get(dom.resolve(index)?)?;
    let mut children = parent
        .children
        .iter()
        .copied()
        .filter(|id| dom.tag(*id).is_some());
    let id = if last {
        children.next_back()
    } else {
        children.next()
    }?;
    Some(dom.register(id))
}

fn rgb(value: &str) -> Option<()> {
    let mut parts = value.strip_prefix("rgb(")?.strip_suffix(')')?.split(',');
    for _ in 0..3 {
        let part = parts.next()?.trim_matches(' ');
        if part.len() > 3 || !part.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        part.parse::<u8>().ok()?;
    }
    parts.next().is_none().then_some(())
}

fn background(dom: &mut Dom, index: usize, value: &str) -> Option<bool> {
    // Only a single RGB declaration can be replaced safely without a
    // CSSOM editor. Reject extra declarations before charging a DOM edit.
    const PREFIX: &str = "background-color:";
    let id = dom.resolve(index)?;
    rgb(value)?;
    if let Some(previous) = dom.attr(id, "style").filter(|s| !s.is_empty()) {
        rgb(previous.strip_prefix(PREFIX)?)?;
    }
    dom.document
        .set_attribute(id, "style", &format!("{PREFIX}{value}"))
        .ok()?;
    Some(true)
}

pub(super) fn bind<'js>(ctx: &Ctx<'js>, api: &Object<'js>, shared: Shared) -> Result<()> {
    let state = shared.clone();
    api.set(
        "lookup",
        Function::new(ctx.clone(), move |key: String| {
            by_id(&mut state.borrow_mut(), &key)
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "query",
        Function::new(ctx.clone(), move |ctx: Ctx<'_>, selector: String| {
            query(&ctx, &mut state.borrow_mut(), &selector)
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "edgeChild",
        Function::new(ctx.clone(), move |index: usize, last: bool| {
            edge_child(&mut state.borrow_mut(), index, last)
        })?,
    )?;
    api.set(
        "background",
        Function::new(ctx.clone(), move |index: usize, value: String| {
            background(&mut shared.borrow_mut(), index, &value)
        })?,
    )?;
    Ok(())
}
