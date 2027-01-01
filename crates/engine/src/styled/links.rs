use super::{NodeId, Scene, run_in};

pub(super) fn bind<'a>(
    doc: &super::Overlay<'_>,
    id: NodeId,
    name: &str,
    attributes: &'a std::collections::BTreeMap<String, String>,
    plan: Option<&run_in::Plan<'_>>,
    scene: &mut Scene,
) -> (Option<usize>, Option<&'a String>) {
    // A moved run-in already has source-order owners. Registering its
    // descendants again would duplicate links and steal fragment IDs.
    let anchor = attributes.get("id");
    if let Some(plan) = plan {
        let first = anchor.filter(|key| plan.anchors.get(key.as_str()) == Some(&id));
        (plan.links.get(&id).copied(), first)
    } else {
        (register(doc, id, name, attributes, scene), anchor)
    }
}

pub(super) fn register(
    doc: &super::Overlay<'_>,
    id: NodeId,
    name: &str,
    attributes: &std::collections::BTreeMap<String, String>,
    scene: &mut Scene,
) -> Option<usize> {
    let target = if let Some(own) = doc.targets.and_then(|all| all.get(&id)) {
        own
    } else if name == "a" {
        let href = attributes.get("href")?;
        // Reserve the control namespace for the separate page table.
        if href.starts_with('\u{1f}') {
            return None;
        }
        href
    } else {
        return None;
    };
    let index = scene.links.len();
    scene.links.push(target.clone());
    Some(index)
}

pub(super) fn compact_links(scene: &mut Scene) {
    // Empty anchors can disappear when whitespace collapses. Allocate focus
    // indices only for links that still have a visible fragment after wrapping.
    let mut indices = vec![None; scene.links.len()];
    for item in &scene.items {
        if let Some(link) = item.link
            && item.visible().width > 0.
            && item.visible().height > 0.
        {
            indices[link] = Some(0);
        }
    }
    for (href, index) in std::mem::take(&mut scene.links)
        .into_iter()
        .zip(&mut indices)
    {
        if index.is_some() {
            *index = Some(scene.links.len());
            scene.links.push(href);
        }
    }
    for item in &mut scene.items {
        item.link = item.link.and_then(|old| indices[old]);
    }
    for run in &mut scene.runs {
        run.link = run.link.and_then(|old| indices[old]);
    }
}
