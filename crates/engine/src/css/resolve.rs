use super::*;

pub(super) fn resolve<'a>(
    doc: &'a Document,
    linked: &dyn Fn(&str) -> Option<&'a str>,
    policy: InlinePolicy,
    width: Option<f64>,
) -> (HashMap<NodeId, Computed>, bool) {
    let ids = elements(doc);
    let (mut sheets, has_media) = cascade::stylesheets(doc, &ids, linked, policy, width);
    let initial = Computed::default();
    let mut styles = HashMap::with_capacity(ids.len());
    let mut rem = INITIAL_SIZE;
    // Preorder keeps the inheritance stack bounded by HTML nesting depth.
    // Keep only metadata that cannot be recovered from the public values.
    let mut ancestors = vec![(
        doc.root(),
        Edges::all(false),
        container::Context::default(),
        variables::Environment::default(),
        typography::Request::default(),
    )];
    for id in ids {
        let node = doc.get(id).unwrap();
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        while ancestors
            .last()
            .is_some_and(|entry| Some(entry.0) != node.parent)
        {
            ancestors.pop();
        }
        let &(_, parent_solid, context, ref inherited, parent_request) =
            ancestors.last().expect("preorder includes every parent");
        if let Some(positions) = &mut sheets.positions {
            positions.advance(doc, node.parent.unwrap(), ancestors.len());
        }
        let root = node.parent == Some(doc.root());
        let parent = node
            .parent
            .and_then(|id| styles.get(&id))
            .unwrap_or(&initial);
        let control = crate::html::Control::read(name, attributes);
        let mut specified = declaration::defaults(name, attributes, control, context.query_width);
        let inline = if policy.block_attributes {
            ""
        } else {
            attributes.get("style").map_or("", String::as_str)
        };
        let variables = sheets.apply(doc, id, name, inline, &mut specified, inherited);
        let declared = specified
            .display
            .resolve(initial.display, parent.display, |v| v);
        let position = specified
            .position
            .resolve(initial.position, parent.position, |v| v)
            .for_display(declared);
        // CSS 2.2 §9.7 resolves out-of-flow positioning before float.
        // An explicit inherit must also see none on a positioned parent.
        let float = if !position.out_of_flow() {
            specified.float.resolve(Float::None, parent.float(), |v| v)
        } else {
            Float::None
        };
        // Source text must remain hidden even under a universal display rule.
        let display = if control == Some(crate::html::Control::Hidden)
            || attributes.contains_key("hidden")
            || matches!(
                name.as_str(),
                "head" | "style" | "script" | "title" | "meta" | "link" | "base" | "template"
            ) {
            Display::None
        } else {
            declared.adjusted(
                name,
                root,
                context,
                position.out_of_flow() || float != Float::None,
            )
        };
        let mut result = Computed {
            display,
            position,
            list_style_type: specified.list_style_type.resolve(
                initial.list_style_type,
                parent.list_style_type,
                |v| v,
            ),
            ..initial.clone()
        };
        let request = specified.text.resolve(
            parent,
            parent_request,
            rem,
            root,
            specified.wrap,
            &mut result,
        );
        result.set_float(float);
        if root {
            rem = result.font.size;
        }
        // Font-relative signs need the winning sizes. Freeze the foreground
        // before resolving currentcolor in backgrounds and borders.
        let em = result.font.size;
        result.color = specified.color.resolve(initial.color, parent.color, |c| {
            c.resolve(parent.color, em, rem)
        });
        result.background = specified
            .background
            .resolve(0, parent.background, |c| c.resolve(result.color, em, rem));
        let sizing = specified
            .sizing
            .resolve(initial.box_sizing(), parent.box_sizing(), |v| v);
        specified
            .dimensions
            .resolve(name, parent, rem, sizing, &mut result);
        let (solid, colors) = specified
            .border
            .resolve(parent, parent_solid, rem, &mut result);
        if specified.visual.is_some() || colors.is_some() {
            let mut effects = specified
                .visual
                .map_or_else(visual::Effects::default, |draft| {
                    draft.resolve(&result, parent, rem)
                });
            effects.colors = colors;
            result.set_effects(effects);
        }
        let child_context = context.descend(specified.inline_size, &result);
        ancestors.push((id, solid, child_context, variables, request));
        styles.insert(id, result);
    }
    (styles, has_media)
}
