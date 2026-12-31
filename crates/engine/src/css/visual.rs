use super::{
    Computed, Separation,
    computed::LineTags,
    lengths::{BoxLengths, BoxUnits},
    space::Spacing,
};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Geometry {
    pub lengths: BoxLengths,
    pub units: BoxUnits,
    pub line_tags: LineTags,
    pub spacing: Spacing,
}

#[derive(Default)]
pub(super) struct Draft {
    pub overflow: super::declaration::Choice<super::Overflow>,
    pub sticky: super::sticky::Draft,
    pub transform: super::declaration::Choice<super::Transform>,
    pub radius: super::declaration::Choice<super::radius::Radius>,
    // Absent means undeclared, which inherits for both table properties.
    pub spacing: Option<super::declaration::Choice<super::table_model::Spacing>>,
    pub collapse: Option<super::declaration::Choice<bool>>,
    /// Fixed table layout.
    pub fixed: Option<super::declaration::Choice<bool>>,
    pub backdrop: Option<Box<super::backdrop::Draft>>,
    pub stencil: Option<Box<super::backdrop::Draft>>,
    pub ink: Option<super::ink::Draft>,
    pub limits: super::limits::Draft,
    pub text: super::text_spacing::Draft,
    pub flex: Option<Box<super::flex::Draft>>,
    pub extra: Option<Box<super::extra::Draft>>,
    pub generated: Option<Box<super::generated::Draft>>,
}

impl Draft {
    pub fn resolve(self, output: &Computed, parent: &Computed, rem: f64) -> Effects {
        let (gradient, backdrop) = self.backdrop.map_or((None, None), |draft| {
            let inherited = (parent.gradient(), parent.backdrop().cloned());
            draft.resolve(output, inherited, rem)
        });
        // Only a picture can cut a box here. A fade along an edge would hide
        // all of it, so the box stays whole instead.
        let stencil = self.stencil.and_then(|draft| {
            let inherited = (None, parent.stencil().cloned());
            let stack = draft.resolve(output, inherited, rem).1?;
            let cut =
                |layer: &super::backdrop::Layer| matches!(layer.art, super::backdrop::Art::Url(_));
            stack.layers.iter().all(cut).then_some(stack)
        });
        let radius = self
            .radius
            .resolve(None, parent.effects().and_then(|e| e.radius), |r| {
                r.resolve(output.font.size, rem)
            });
        let transform =
            self.transform
                .resolve(None, parent.effects().and_then(|e| e.transform), Some);
        let overflow = self
            .overflow
            .resolve(super::Overflow::Visible, parent.overflow(), |v| v);
        Effects {
            gradient,
            backdrop: backdrop.map(Box::new),
            stencil: stencil.map(Box::new),
            ink: None,
            hug: None,
            overflow,
            transform,
            sticky: self.sticky.resolve(output, parent, rem),
            radius,
            axes: None,
            colors: None,
            limits: self.limits.resolve(output, parent, rem),
            text: None,
            flex: self.flex.and_then(|v| v.resolve(output, parent, rem)),
            extra: self.extra.and_then(|v| v.resolve(output, parent, rem)),
        }
    }
}

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Effects {
    pub overflow: super::Overflow,
    pub sticky: super::sticky::Offsets,
    pub transform: Option<super::Transform>,
    pub radius: Option<[super::Length; 2]>,
    pub colors: Option<super::Edges<u32>>,
    pub(super) axes: Option<Box<[super::lengths::Tail; 2]>>,
    pub gradient: Option<super::Linear>,
    pub backdrop: Option<Box<super::backdrop::Stack>>,
    pub stencil: Option<Box<super::backdrop::Stack>>,
    /// Declarations for the drawings inside this element.
    pub ink: Option<std::sync::Arc<str>>,
    /// A width that follows the content.
    pub hug: Option<super::Hug>,
    // Boxed so other decorated elements pay for one pointer.
    pub limits: Option<Box<super::limits::Limits>>,
    /// Shared by every descendant that inherits the same values.
    pub text: Option<std::sync::Arc<super::text_spacing::TextStyle>>,
    pub flex: Option<Box<super::flex::Flex>>,
    pub extra: Option<Box<super::extra::Extra>>,
}

// Replay compares these dumps across revisions, including decorated
// elements that have no text effect, size limits, flex or rarer values.
impl std::fmt::Debug for Effects {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("Effects");
        s.field("overflow", &self.overflow)
            .field("sticky", &self.sticky)
            .field("transform", &self.transform)
            .field("radius", &self.radius)
            .field("colors", &self.colors)
            .field("gradient", &self.gradient);
        if let Some(backdrop) = &self.backdrop {
            s.field("backdrop", backdrop);
        }
        if let Some(stencil) = &self.stencil {
            s.field("stencil", stencil);
        }
        if let Some(hug) = &self.hug {
            s.field("hug", hug);
        }
        if let Some(ink) = &self.ink {
            s.field("ink", ink);
        }
        if let Some(axes) = &self.axes {
            s.field("axes", axes);
        }
        if let Some(limits) = &self.limits {
            s.field("limits", limits);
        }
        if let Some(text) = &self.text {
            s.field("text", text);
        }
        if let Some(flex) = &self.flex {
            s.field("flex", flex);
        }
        if let Some(extra) = &self.extra {
            s.field("extra", extra);
        }
        s.finish()
    }
}

// Keep the original full-precision payload inline for ordinary boxes.
// An owned extension avoids charging every entry for rarely used effects
// and lets retained styles outlive both the document and declaration list.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Model {
    Plain(Geometry),
    Extended(Box<(Geometry, Effects, Option<Box<Separation>>)>),
}

impl Computed {
    #[inline]
    pub(super) fn geometry(&self) -> &Geometry {
        match &self.model {
            Model::Plain(data) => data,
            Model::Extended(data) => &data.0,
        }
    }

    #[inline]
    pub(super) fn geometry_mut(&mut self) -> &mut Geometry {
        match &mut self.model {
            Model::Plain(data) => data,
            Model::Extended(data) => &mut data.0,
        }
    }

    #[inline]
    pub(crate) fn effects(&self) -> Option<&Effects> {
        match &self.model {
            Model::Plain(_) => None,
            Model::Extended(data) => Some(&data.1),
        }
    }

    pub(super) fn effects_mut(&mut self) -> Option<&mut Effects> {
        match &mut self.model {
            Model::Plain(_) => None,
            Model::Extended(data) => Some(&mut data.1),
        }
    }

    pub(super) fn set_effects(&mut self, effects: Effects) {
        if effects != Effects::default() {
            self.model = Model::Extended(Box::new((self.geometry().clone(), effects, None)));
        }
    }

    /// The rare values of this style, starting from `first` if it has none.
    /// `first` must differ from the default.
    pub(super) fn extend(&mut self, first: Effects) -> &mut Effects {
        if self.effects().is_none() {
            self.set_effects(first);
        }
        self.effects_mut().expect("just extended")
    }

    pub(super) fn set_hug(&mut self, hug: Option<super::Hug>) {
        if hug.is_some() {
            self.extend(Effects {
                hug,
                ..Effects::default()
            })
            .hug = hug;
        }
    }

    pub(crate) fn hug(&self) -> Option<super::Hug> {
        self.effects()?.hug
    }

    pub(super) fn table(&self) -> Option<Separation> {
        match &self.model {
            Model::Plain(_) => None,
            Model::Extended(data) => data.2.as_deref().copied(),
        }
    }

    // Call after `set_effects`, which replaces the whole extension.
    pub(super) fn set_table(&mut self, value: Separation) {
        if value == Separation::default() {
            return;
        }
        let value = Some(Box::new(value));
        match &mut self.model {
            Model::Plain(geometry) => {
                let data = (geometry.clone(), Effects::default(), value);
                self.model = Model::Extended(Box::new(data));
            }
            Model::Extended(data) => data.2 = value,
        }
    }
}

// Preserve the public debug stream used for cross-revision style replay.
// Include new values only on elements that actually carry them.
impl std::fmt::Debug for Computed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let g = self.geometry();
        let mut s = f.debug_struct("Computed");
        s.field("display", &self.display)
            .field("position", &self.position)
            .field("list_style_type", &self.list_style_type)
            .field("lengths", &g.lengths)
            .field("units", &g.units)
            .field("border_width", &self.border_width)
            .field("border_color", &self.border_color)
            .field("font", &self.font)
            .field("line_height", &self.line_height)
            .field("line_tags", &g.line_tags)
            .field("line_value", &self.line_value)
            .field("underline", &self.underline)
            .field("spacing", &g.spacing)
            .field("color", &self.color)
            .field("background", &self.background);
        if let Some(effects) = self.effects() {
            s.field("effects", effects);
        }
        if let Some(table) = self.table() {
            s.field("table", &table);
        }
        s.finish()
    }
}
