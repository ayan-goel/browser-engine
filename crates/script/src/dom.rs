use engine::html::{Document, NodeId, NodeKind};
use rquickjs::{Ctx, Exception, Function, Object, Result};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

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
    fn register(&mut self, id: NodeId) -> usize {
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
    let state = shared.clone();
    api.set(
        "lookup",
        Function::new(ctx.clone(), move |key: String| {
            let mut dom = state.borrow_mut();
            let id = dom
                .walk(dom.document.root())
                .find(|id| dom.attr(*id, "id") == Some(&key))?;
            Some(dom.register(id))
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "firstTag",
        Function::new(ctx.clone(), move |ctx: Ctx<'_>, name: String| {
            // Matching a prefix of an unsupported selector could put the
            // listener or its mutation on a different element.
            if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphabetic()) {
                return Err(Exception::throw_syntax(&ctx, "expected one tag name"));
            }
            let mut dom = state.borrow_mut();
            let id = dom.walk(dom.document.root()).find(|id| {
                dom.tag(*id)
                    .is_some_and(|tag| tag.eq_ignore_ascii_case(&name))
            });
            Ok(id.map(|id| dom.register(id)))
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "create",
        Function::new(ctx.clone(), move |name: String| {
            let mut dom = state.borrow_mut();
            let id = dom.document.create_element(&name).ok()?;
            Some(dom.register(id))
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
        "get",
        Function::new(ctx.clone(), move |index: usize, name: String| {
            let dom = state.borrow();
            Some(
                dom.attr(dom.resolve(index)?, &name.to_ascii_lowercase())?
                    .to_owned(),
            )
        })?,
    )?;
    let state = shared.clone();
    api.set(
        "set",
        Function::new(
            ctx.clone(),
            move |index: usize, name: String, value: String| {
                let mut dom = state.borrow_mut();
                let id = dom.resolve(index)?;
                dom.document
                    .set_attribute(id, &name, &value)
                    .ok()
                    .map(|_| true)
            },
        )?,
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
        Function::new(ctx.clone(), move |index: usize, child: usize| {
            let mut dom = state.borrow_mut();
            let (parent, child) = (dom.resolve(index)?, dom.resolve(child)?);
            dom.document.append_child(parent, child).ok().map(|_| true)
        })?,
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
    setup.call((api,))
}
