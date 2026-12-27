use super::*;
use std::collections::BTreeMap;

type Ancestor<'a> = (
    NodeId,
    Edges<bool>,
    container::Context,
    variables::Environment<'a>,
    typography::Request,
);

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
    let mut tables = table_model::Inherited::default();
    // Preorder keeps the inheritance stack bounded by HTML nesting depth.
    // Keep only metadata that cannot be recovered from the public values.
    let mut ancestors: Vec<Ancestor<'_>> = vec![(
        doc.root(),
        Edges::all(false),
        container::Context::default(),
        variables::Environment::default(),
        typography::Request::default(),
    )];
    static PLAIN: BTreeMap<String, String> = BTreeMap::new();
    let mut boxes = generated::Boxes::default();
    let quirks = doc.quirks() == crate::html::Quirks::Full;
    let mut page = None;
    let mut ids = ids.into_iter();
    while let Some((id, side)) = boxes
        .next()
        .map(|(owner, side)| (owner, Some(side)))
        .or_else(|| ids.next().map(|id| (id, None)))
    {
        // A generated box is a child of its owner with no name or
        // attributes, and shares every later step with an element.
        let (owner, name, attributes) = match side {
            Some(side) => (Some(id), side.name(), &PLAIN),
            None => {
                let node = doc.get(id).unwrap();
                let NodeKind::Element { name, attributes } = &node.kind else {
                    continue;
                };
                (node.parent, name.as_str(), attributes)
            }
        };
        while ancestors.last().is_some_and(|entry| Some(entry.0) != owner) {
            ancestors.pop();
        }
        tables.leave(ancestors.len());
        let &(_, parent_solid, context, ref inherited, parent_request) =
            ancestors.last().expect("preorder includes every parent");
        if let Some(positions) = &mut sheets.positions
            && side.is_none()
        {
            positions.advance(doc, owner.unwrap(), ancestors.len());
        }
        let root = owner == Some(doc.root());
        let parent = owner.and_then(|id| styles.get(&id)).unwrap_or(&initial);
        let control = crate::html::Control::read(name, attributes);
        let mut specified = declaration::defaults(name, attributes, control, context.query_width());
        ua::apply(doc, owner, name, attributes, parent, &mut specified);
        if quirks && side.is_none() {
            ua::quirks::apply(doc, id, owner, name, page, &mut specified);
        }
        let inline = if policy.block_attributes {
            ""
        } else {
            attributes.get("style").map_or("", String::as_str)
        };
        let variables = sheets.apply(doc, (id, side), name, inline, &mut specified, inherited);
        let source = boxes.source(id, side, &mut specified);
        if side.is_some() && source.is_none() {
            continue;
        }
        let sides = match side {
            None => sheets.sides(doc, id),
            Some(_) => [false; 2],
        };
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
                name,
                "head"
                    | "style"
                    | "script"
                    | "title"
                    | "meta"
                    | "link"
                    | "base"
                    | "template"
                    | "noembed"
                    | "noframes"
            )
            || ua::stray_form(doc, owner, name)
        {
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
            list_style_type: specified.list.kind(parent),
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
        result.set_hidden(extra::hidden(&specified, parent));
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
        if quirks && name == "body" && page.is_none() {
            page = Some(result.color);
        }
        result.background = specified
            .background
            .resolve(0, parent.background, |c| c.resolve(result.color, em, rem));
        let sizing = specified
            .sizing
            .resolve(initial.box_sizing(), parent.box_sizing(), |v| v);
        // The tags and optional coefficients form one computed value.
        // Attach the pair before any query or child reads the axes.
        let axes = specified
            .dimensions
            .resolve(name, parent, rem, sizing, &mut result);
        specified.vertical.store(parent, &mut result);
        specified.list.store(parent, &mut result);
        let (solid, colors) = specified
            .border
            .resolve(parent, parent_solid, rem, &mut result);
        let draft = specified.visual.as_deref();
        let separation = tables.enter((ancestors.len(), name), draft, &result, parent, rem);
        let spacing = draft.map(|v| v.text);
        let reset = text_spacing::Reset::of(name, control.is_some());
        let extra = draft.and_then(|v| v.extra.as_deref());
        let shift = inline_shift::resolve(extra, parent, &result, rem);
        let own = (specified.text.underline, extra.map(|e| &e.decoration));
        let (underline, lines) = decoration::resolve(own, parent, &result, rem, control.is_some());
        result.underline = underline;
        let text = text_spacing::resolve(spacing, reset, parent, em, rem);
        let mut text = text_spacing::place(text, shift, lines);
        if side.is_some() {
            text = Some(text_spacing::generated(text));
        }
        if specified.visual.is_some() || colors.is_some() || text.is_some() || axes.is_some() {
            let mut effects = specified
                .visual
                .map_or_else(visual::Effects::default, |draft| {
                    draft.resolve(&result, parent, rem)
                });
            effects.axes = axes.map(Box::new);
            effects.colors = colors;
            effects.text = text;
            result.set_effects(effects);
        }
        result.set_table(separation);
        if let (Some(side), Some(source)) = (side, source) {
            boxes.store((id, side), source, result);
            continue;
        }
        boxes.queue(id, name, result.display, sides);
        let child_context = context.descend(specified.inline_size, &result);
        ancestors.push((id, solid, child_context, variables, request));
        styles.insert(id, result);
    }
    boxes.finish(doc, &mut styles);
    (styles, has_media)
}

#[test]
#[cfg(target_pointer_width = "64")]
fn font_request_fits_the_previous_ancestor_budget() {
    // The stack grows geometrically. Bound one entry at its pre-alias size
    // so deeper trees cannot multiply extra padding across spare capacity.
    let bytes = size_of::<Ancestor>();
    assert!(bytes <= 72, "{bytes} bytes per ancestor");
}

#[test]
fn a_zero_width_container_and_an_unknown_one_inherit_distinctly() {
    let html = "<style>span{line-height:13px;line-height:calc(10cqw)}</style>
        <main style='container-type:inline-size;width:125px'>
        <div style='container-type:inline-size;width:0'><span id=a></span></div>
        <div style='container-type:inline-size'><span id=b></span></div>
        <div style='width:25px'><span id=c></span></div>
        <div style='width:0'><div style='container-type:inline-size;width:50%'>
        <span id=d></span></div></div></main>";
    for (id, expected) in [("a", 0.), ("b", 13.), ("c", 12.5), ("d", 0.)] {
        assert_eq!(tests::style(html, id).line_height, expected, "{id}");
    }
}
