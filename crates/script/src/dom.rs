use engine::html::{Document, EditError, NodeId, NodeKind};
use rquickjs::{Ctx, Exception, Function, Object, Result};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

mod attributes;
mod elements;
#[cfg(not(feature = "reserved-vm"))]
pub mod lists;

pub type Shared = Rc<RefCell<Dom>>;

pub struct Dom {
    pub document: Document,
    pub offline: crate::offline::Offline,
    handles: Vec<NodeId>,
    indices: HashMap<NodeId, usize>,
}

impl Dom {
    pub fn new(document: Document) -> Shared {
        Rc::new(RefCell::new(Self {
            document,
            offline: Default::default(),
            handles: Vec::new(),
            indices: HashMap::new(),
        }))
    }

    // INVARIANT: indices belong to one VM. Never expose arena coordinates
    // or recycle a wrapper index, even after its element is removed.
    pub fn register(&mut self, id: NodeId) -> usize {
        *self.indices.entry(id).or_insert_with(|| {
            self.handles.push(id);
            self.handles.len() - 1
        })
    }

    pub fn resolve(&self, index: usize) -> Option<NodeId> {
        self.handles.get(index).copied()
    }

    pub fn walk(&self, start: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let mut stack = vec![start];
        std::iter::from_fn(move || {
            let id = stack.pop()?;
            stack.extend(self.document.get(id)?.children.iter().rev());
            Some(id)
        })
    }

    pub fn attr(&self, id: NodeId, key: &str) -> Option<&str> {
        match &self.document.get(id)?.kind {
            NodeKind::Element { attributes, .. } => attributes.get(key).map(String::as_str),
            _ => None,
        }
    }

    pub fn tag(&self, id: NodeId) -> Option<&str> {
        match &self.document.get(id)?.kind {
            NodeKind::Element { name, .. } => Some(name),
            _ => None,
        }
    }

    fn text(&self, root: NodeId) -> String {
        self.walk(root)
            .filter_map(|id| match &self.document.get(id)?.kind {
                NodeKind::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    fn event_path(&mut self, index: usize) -> Option<Vec<Option<usize>>> {
        let mut id = self.resolve(index)?;
        let mut path = Vec::new();
        // The document is never an element handle. Only reaching its
        // actual root adds the final marker. Detached parents end early.
        // Snapshot under one borrow before any page listener can move it.
        while let Some(parent) = self.document.get(id)?.parent {
            if parent == self.document.root() {
                path.push(None);
                break;
            }
            if self.tag(parent).is_none() {
                // Preserve the existing boundary at a foreign parent.
                break;
            }
            path.push(Some(self.register(parent)));
            id = parent;
        }
        Some(path)
    }

    pub fn scripts(&self) -> Vec<String> {
        self.walk(self.document.root())
            .filter(|id| {
                self.tag(*id) == Some("script")
                    && self.attr(*id, "src").is_none()
                    && matches!(self.attr(*id, "type"), None | Some("" | "text/javascript"))
            })
            .map(|id| self.text(id))
            .collect()
    }
}

pub fn install(ctx: Ctx<'_>, shared: Shared) -> Result<()> {
    let api = Object::new(ctx.clone())?;
    crate::offline::bind(&ctx, &api, shared.clone())?;
    elements::bind(&ctx, &api, shared.clone())?;
    attributes::bind(&ctx, &api, shared.clone())?;
    let state = shared.clone();
    api.set(
        "create",
        Function::new(ctx.clone(), move |ctx: Ctx<'_>, name: String| {
            let result = state.borrow_mut().document.create_element(&name);
            let id = edited(&ctx, result)?;
            Ok::<_, rquickjs::Error>(state.borrow_mut().register(id))
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "eventPath",
        Function::new(ctx.clone(), move |index: usize| {
            state.borrow_mut().event_path(index)
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "parent",
        Function::new(ctx.clone(), move |index: usize| {
            let mut dom = state.borrow_mut();
            let id = dom.document.get(dom.resolve(index)?)?.parent?;
            dom.tag(id)?;
            Some(dom.register(id))
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "text",
        Function::new(ctx.clone(), move |index: usize| {
            let dom = state.borrow();
            Some(dom.text(dom.resolve(index)?))
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "replace",
        Function::new(ctx.clone(), move |index: usize, text: String| {
            let mut dom = state.borrow_mut();
            let id = dom.resolve(index)?;
            dom.document.set_text_content(id, &text).ok().map(|_| true)
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "append",
        Function::new(
            ctx.clone(),
            move |ctx: Ctx<'_>, index: usize, children: Vec<usize>| {
                let mut dom = state.borrow_mut();
                let invalid = || Exception::throw_type(&ctx, "invalid element");
                let parent = dom.resolve(index).ok_or_else(invalid)?;
                let ids = children
                    .into_iter()
                    .map(|i| dom.resolve(i).ok_or_else(invalid))
                    .collect::<Result<Vec<_>>>()?;
                let result = dom.document.append_children(parent, &ids);
                drop(dom);
                edited(&ctx, result)
            },
        )?,
    )?;
    api.set(
        "remove",
        Function::new(ctx.clone(), move |index: usize| {
            let mut dom = shared.borrow_mut();
            let id = dom.resolve(index)?;
            dom.document.remove(id).ok().map(|_| true)
        })?,
    )?;
    let setup: Function = ctx.eval(include_str!("dom.js"))?;
    let classes: Function = ctx.eval(include_str!("dom/classes.js"))?;
    let dataset: Function = ctx.eval(include_str!("dom/dataset.js"))?;
    let dispatch: Function = ctx.eval(include_str!("dom/dispatch.js"))?;
    setup.call::<_, ()>((api, classes, dataset, dispatch))?;
    // The synthetic event subclasses share the dispatcher installed above.
    // No page script runs between these two bootstrap steps.
    ctx.eval(include_str!("dom/events.js"))
}

// Release the document borrow before constructing a named error. Setting
// its name could invoke a setter installed by fixture code.
fn edited<T>(ctx: &Ctx<'_>, result: std::result::Result<T, EditError>) -> Result<T> {
    let name = match result {
        Ok(value) => return Ok(value),
        Err(EditError::Cycle) => "HierarchyRequestError",
        Err(EditError::InvalidName) => "InvalidCharacterError",
        Err(_) => return Err(Exception::throw_type(ctx, "invalid DOM edit")),
    };
    let error = Exception::from_message(ctx.clone(), "invalid DOM edit")?;
    error.as_object().set("name", name)?;
    Err(error.throw())
}
