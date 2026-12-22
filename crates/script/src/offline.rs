use crate::dom::{Dom, Shared};
use engine::html::NodeId;
use resources::Url;
use rquickjs::{Ctx, Function, Object, Result};
use std::collections::HashMap;

mod encode;

// Keep synthetic requests here only until assertions or document teardown.
// Never serialize them into a worker result, history or diagnostic.
#[derive(Default)]
pub struct Offline {
    edits: HashMap<NodeId, String>,
    edit_bytes: usize,
    pub submissions: Vec<Submission>,
    pub reads: usize,
}

pub enum Submission {
    Get(Url),
    Post(Url, String),
}

fn route(reference: &str, expected: &str) -> Option<Url> {
    // Parsing confers no authority. Match the complete fragment-free key
    // before constructing any request, with no transport fallback.
    let base = Url::parse("fixture://reader/interactive.html").ok()?;
    let target = base.join(reference).ok()?;
    (target.document_key() == expected).then(|| Url::parse(expected).unwrap())
}

fn text_input(dom: &Dom, node: NodeId) -> bool {
    dom.tag(node) == Some("input")
        && dom
            .attr(node, "type")
            .unwrap_or("text")
            .eq_ignore_ascii_case("text")
}

fn value(dom: &Dom, node: NodeId) -> String {
    dom.offline.edits.get(&node).cloned().unwrap_or_else(|| {
        dom.attr(node, "value")
            .unwrap_or_default()
            .replace(['\n', '\r'], "")
    })
}

fn submit(dom: &mut Dom, form: NodeId) -> Option<bool> {
    // Keep at most eight bounded in-memory observations for one test page.
    // Detached forms and unsupported encodings cannot initiate submissions.
    if dom.offline.submissions.len() >= 8
        || dom.tag(form) != Some("form")
        || !dom.walk(dom.document.root()).any(|id| id == form)
        || dom
            .attr(form, "enctype")
            .is_some_and(|s| s != "application/x-www-form-urlencoded")
    {
        return None;
    }
    let url = route(dom.attr(form, "action")?, "fixture://reader/submit")?;
    let method = dom.attr(form, "method").unwrap_or("get");
    let mut data = String::new();
    for id in dom.walk(form) {
        if !text_input(dom, id) || dom.attr(id, "disabled").is_some() {
            continue;
        }
        if let Some(name) = dom.attr(id, "name").filter(|s| !s.is_empty()) {
            encode::pair(&mut data, name, &value(dom, id))?;
        }
    }
    let request = if method.eq_ignore_ascii_case("get") {
        Submission::Get(url.join(&format!("?{data}")).ok()?)
    } else if method.eq_ignore_ascii_case("post") {
        Submission::Post(url, data)
    } else {
        return None;
    };
    dom.offline.submissions.push(request);
    Some(true)
}

pub fn bind<'js>(ctx: &Ctx<'js>, api: &Object<'js>, shared: Shared) -> Result<()> {
    let state = shared.clone();
    api.set(
        "value",
        Function::new(ctx.clone(), move |index: usize| {
            let dom = state.borrow();
            let id = dom.resolve(index)?;
            text_input(&dom, id).then(|| value(&dom, id))
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "edit",
        Function::new(ctx.clone(), move |index: usize, text: String| {
            let mut dom = state.borrow_mut();
            let id = dom.resolve(index)?;
            // Bound Rust-owned strings independently of the VM's allocator.
            if !text_input(&dom, id) || text.len() > 8192 - dom.offline.edit_bytes {
                return None;
            }
            dom.offline.edit_bytes += text.len();
            dom.offline.edits.insert(id, text.replace(['\r', '\n'], ""));
            Some(true)
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "submit",
        Function::new(ctx.clone(), move |index: usize| {
            let mut dom = state.borrow_mut();
            let id = dom.resolve(index)?;
            submit(&mut dom, id)
        })?,
    )?;
    api.set(
        "read",
        Function::new(ctx.clone(), move |reference: String| {
            route(&reference, "fixture://reader/data")?;
            shared.borrow_mut().offline.reads += 1;
            Some("fixture response")
        })?,
    )?;
    Ok(())
}
