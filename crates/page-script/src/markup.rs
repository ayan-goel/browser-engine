//! A parsed document as one flat list, which costs one call instead of many.
use engine::html::{Document, NodeId, NodeKind, parse};
use rquickjs::{Array, Ctx, Result};

pub fn flat<'js>(ctx: &Ctx<'js>, html: &str, whole: bool) -> Result<Array<'js>> {
    let out = Array::new(ctx.clone())?;
    // A template takes any content, also rows without a table around them.
    let wrapped = (!whole).then(|| format!("<!doctype html><body><template>{html}</template>"));
    let source = wrapped.as_deref().unwrap_or(html);
    let Ok(doc) = parse([source.as_bytes()], Some("utf-8")) else {
        return Ok(out);
    };
    let root = if whole {
        Some(doc.root())
    } else {
        template(&doc, doc.root())
    };
    let mut writer = Writer { out, at: 0 };
    if let Some(node) = root.and_then(|id| doc.get(id)) {
        for id in &node.children {
            writer.node(&doc, *id)?;
        }
    }
    Ok(writer.out)
}

fn template(doc: &Document, id: NodeId) -> Option<NodeId> {
    let node = doc.get(id)?;
    if matches!(&node.kind, NodeKind::Element { name, .. } if name == "template") {
        return Some(id);
    }
    node.children.iter().find_map(|id| template(doc, *id))
}

struct Writer<'js> {
    out: Array<'js>,
    at: usize,
}

impl<'js> Writer<'js> {
    fn put(&mut self, value: impl rquickjs::IntoJs<'js>) -> Result<()> {
        self.out.set(self.at, value)?;
        self.at += 1;
        Ok(())
    }

    // The parser bounds the depth of the tree, and so of this recursion.
    fn node(&mut self, doc: &Document, id: NodeId) -> Result<()> {
        let Some(node) = doc.get(id) else {
            return Ok(());
        };
        match &node.kind {
            NodeKind::Element { name, attributes } | NodeKind::Foreign { name, attributes } => {
                self.put(1)?;
                self.put(name.as_str())?;
                self.put(matches!(node.kind, NodeKind::Foreign { .. }))?;
                self.put(attributes.len() as u32)?;
                for (key, value) in attributes {
                    self.put(key.as_str())?;
                    self.put(value.as_str())?;
                }
                for id in &node.children {
                    self.node(doc, *id)?;
                }
                self.put(0)
            }
            NodeKind::Text(text) => {
                self.put(3)?;
                self.put(text.as_str())
            }
            NodeKind::Comment(text) => {
                self.put(8)?;
                self.put(text.as_str())
            }
            NodeKind::Doctype(text) => {
                self.put(10)?;
                self.put(text.as_str())
            }
            NodeKind::Document => Ok(()),
        }
    }
}
