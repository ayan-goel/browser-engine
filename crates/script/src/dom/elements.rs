use super::{Dom, Shared};
use engine::css::SimpleSelector;
use rquickjs::{Ctx, Exception, Function, Object, Result};

fn by_id(dom: &mut Dom, key: &str) -> Option<usize> {
    let id = dom
        .walk(dom.document.root())
        .find(|id| dom.attr(*id, "id") == Some(key))?;
    Some(dom.register(id))
}

fn document_node(dom: &mut Dom, part: &str) -> Option<usize> {
    // A subtree can outlive its attachment. Resolve only direct children
    // on each read, then reuse the document's existing wrapper index.
    let child = |parent, tag: &str| {
        dom.document
            .get(parent)?
            .children
            .iter()
            .copied()
            .find(|id| dom.tag(*id) == Some(tag))
    };
    let html = child(dom.document.root(), "html")?;
    let id = match part {
        "html" => html,
        "head" | "body" => child(html, part)?,
        _ => return None,
    };
    Some(dom.register(id))
}

fn query(
    ctx: &Ctx<'_>,
    dom: &mut Dom,
    root: Option<usize>,
    selector: &str,
    all: bool,
) -> Result<Vec<usize>> {
    let test = SimpleSelector::parse(selector)
        .ok_or_else(|| Exception::throw_syntax(ctx, "expected a simple selector"))?;
    let start = match root {
        None => dom.document.root(),
        Some(index) => dom
            .resolve(index)
            .ok_or_else(|| Exception::throw_type(ctx, "invalid root"))?,
    };
    // Exclude the receiver even in detached trees. Collect IDs in preorder
    // before registering wrappers, so later edits cannot reorder the result.
    let matches: Vec<_> = dom
        .walk(start)
        .skip(1)
        .filter(|&id| test.matches(&dom.document, id))
        .take(if all { usize::MAX } else { 1 })
        .collect();
    Ok(matches.into_iter().map(|id| dom.register(id)).collect())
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
        "documentNode",
        Function::new(ctx.clone(), move |part: String| {
            document_node(&mut state.borrow_mut(), &part)
        })?,
    )?;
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
        Function::new(
            ctx.clone(),
            move |ctx: Ctx<'_>, root: Option<usize>, selector: String, all: bool| {
                query(&ctx, &mut state.borrow_mut(), root, &selector, all)
            },
        )?,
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
