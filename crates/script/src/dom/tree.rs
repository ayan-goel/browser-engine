use super::{Dom, Shared};
use rquickjs::{Ctx, Function, Object, Result};

impl Dom {
    fn contains(&self, root: Option<usize>, index: usize) -> Option<bool> {
        let ancestor = match root {
            Some(handle) => self.resolve(handle)?,
            None => self.document.root(),
        };
        // Follow the current native chain without allocating wrappers.
        // Removal clears the subtree root's parent, not its descendants.
        let mut current = Some(self.resolve(index)?);
        while let Some(node) = current {
            if node == ancestor {
                return Some(true);
            }
            current = self.document.get(node)?.parent;
        }
        Some(false)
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
}

pub(super) fn bind<'js>(ctx: &Ctx<'js>, api: &Object<'js>, shared: Shared) -> Result<()> {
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
    api.set(
        "contains",
        Function::new(ctx.clone(), move |root: Option<usize>, index: usize| {
            shared.borrow().contains(root, index)
        })?,
    )?;
    Ok(())
}
