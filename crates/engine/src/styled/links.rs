use super::Scene;

pub(super) fn register(
    name: &str,
    attributes: &std::collections::BTreeMap<String, String>,
    scene: &mut Scene,
) -> Option<usize> {
    if name != "a" {
        return None;
    }
    let index = scene.links.len();
    scene.links.push(attributes.get("href")?.clone());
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
