//! The page renderer can suggest a GET field. It never receives typed text.
use engine::html::{Document, NodeId, NodeKind};
use std::collections::{BTreeMap, HashMap};

const PREFIX: &str = "\u{1f}get:";
type Attributes = BTreeMap<String, String>;

/// This checks only the hit record's grammar. The session must independently
/// validate the field name and resolve the action against its own document.
pub fn search_target(target: &str) -> Option<(&str, &str)> {
    let (key, action) = target.strip_prefix(PREFIX)?.split_once(':')?;
    (target.len() <= 256
        && !key.is_empty()
        && key.bytes().all(|b| b.is_ascii_alphanumeric())
        && action.bytes().all(|b| b.is_ascii_graphic() && b != b'\\'))
    .then_some((key, action))
}

fn value<'a>(attrs: &'a Attributes, key: &str, default: &'a str) -> &'a str {
    attrs.get(key).map_or(default, String::as_str)
}

fn allowed(attrs: &Attributes) -> bool {
    !attrs.contains_key("disabled")
        && !attrs.contains_key("hidden")
        && !attrs.contains_key("readonly")
        && !attrs.keys().any(|k| k.starts_with("form"))
        && ["on", "off"]
            .iter()
            .any(|mode| value(attrs, "autocomplete", "on").eq_ignore_ascii_case(mode))
}

pub(super) fn controls(doc: &Document) -> HashMap<NodeId, String> {
    let mut out = HashMap::new();
    let mut stack = vec![doc.root()];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get(id) else { continue };
        if let NodeKind::Element { name, attributes } = &node.kind {
            // External ownership would require reassociating controls in
            // tree order, including controls outside the form's subtree.
            if attributes.contains_key("form") {
                return HashMap::new();
            }
            if attributes.contains_key("hidden")
                || (name == "fieldset" && attributes.contains_key("disabled"))
            {
                continue;
            }
            if name == "form" {
                if let Some((ids, target)) = single(doc, attributes, &node.children) {
                    for control in ids {
                        out.insert(control, target.clone());
                    }
                }
                continue;
            }
        }
        stack.extend_from_slice(&node.children);
    }
    out
}

fn single(doc: &Document, form: &Attributes, children: &[NodeId]) -> Option<(Vec<NodeId>, String)> {
    if !value(form, "method", "get").eq_ignore_ascii_case("get")
        || !value(form, "target", "_self").eq_ignore_ascii_case("_self")
        || !value(form, "enctype", "application/x-www-form-urlencoded")
            .eq_ignore_ascii_case("application/x-www-form-urlencoded")
        || !value(form, "accept-charset", "utf-8").eq_ignore_ascii_case("utf-8")
        || !allowed(form)
    {
        return None;
    }
    let mut stack = children.to_vec();
    let mut key = None;
    let mut ids = Vec::new();
    while let Some(id) = stack.pop() {
        let node = doc.get(id)?;
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        stack.extend_from_slice(&node.children);
        match name.as_str() {
            "input" | "button" if allowed(attributes) => {
                let button = name == "button";
                let kind = value(attributes, "type", if button { "submit" } else { "text" });
                if !button
                    && (kind.eq_ignore_ascii_case("text") || kind.eq_ignore_ascii_case("search"))
                {
                    if key.is_some() || attributes.contains_key("dirname") {
                        return None;
                    }
                    key = Some(attributes.get("name")?);
                } else if !kind.eq_ignore_ascii_case("submit") || attributes.contains_key("name") {
                    return None;
                }
                // One field and at most one submitter bound both copies
                // of the metadata, even on an oversized malformed form.
                if ids.len() == 2 {
                    return None;
                }
                ids.push(id);
            }
            "input" | "button" | "select" | "textarea" | "object" | "form" | "a" => return None,
            _ if attributes.contains_key("hidden") || attributes.contains_key("disabled") => {
                return None;
            }
            _ => {}
        }
    }
    let target = format!("{PREFIX}{}:{}", key?, value(form, "action", ""));
    search_target(&target)?;
    Some((ids, target))
}
