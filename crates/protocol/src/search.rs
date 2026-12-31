//! The page renderer can suggest a GET field. It never receives typed text.
use engine::html::{Document, NodeId, NodeKind};
use engine::map::HashMap;
use std::collections::BTreeMap;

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
    let mut out = HashMap::default();
    let mut stack = vec![doc.root()];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get(id) else { continue };
        if let NodeKind::Element { name, attributes } = &node.kind {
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

/// A form with one field for words. Controls outside its subtree that name it
/// are left out, since nothing but that field is ever sent.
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
        // It belongs to the form it names, wherever it stands.
        if attributes.contains_key("form") {
            continue;
        }
        let press = |ids: &mut Vec<NodeId>| {
            // A button can send the form elsewhere, and pressing Return
            // would follow it.
            if attributes.keys().any(|key| key.starts_with("form")) {
                return None;
            }
            if !attributes.contains_key("disabled") {
                ids.push(id);
            }
            Some(())
        };
        match name.as_str() {
            "input" => {
                let kind = value(attributes, "type", "text").to_ascii_lowercase();
                match kind.as_str() {
                    "text" | "search" => {
                        if key.is_some()
                            || !allowed(attributes)
                            || attributes.contains_key("dirname")
                        {
                            return None;
                        }
                        key = Some(attributes.get("name")?);
                        ids.insert(0, id);
                    }
                    // The page's own values stay behind. A person approves
                    // the words and the recipient, and nothing else is sent.
                    "hidden" | "checkbox" | "radio" | "reset" | "button" => {}
                    "submit" | "image" => press(&mut ids)?,
                    // Anything else asks for more than a search does.
                    _ => return None,
                }
            }
            "button" => {
                if value(attributes, "type", "submit").eq_ignore_ascii_case("submit") {
                    press(&mut ids)?;
                }
            }
            "textarea" | "object" | "form" => return None,
            _ => {}
        }
    }
    // The field and its first button. A longer list would only repeat them.
    ids.truncate(2);
    let target = format!("{PREFIX}{}:{}", key?, value(form, "action", ""));
    search_target(&target)?;
    Some((ids, target))
}
