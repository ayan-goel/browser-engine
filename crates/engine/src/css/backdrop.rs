//! Pictures and gradients behind a box, in layers, and the stencils that cut
//! a box to the shape of a picture.
use super::{
    Computed, Linear,
    color::Color,
    declaration::{Choice, Specified},
    gradient::{self, Ramp},
    object::{Axis, Offset, Position, component},
    token::{
        Token::{self, *},
        escaped, trim,
    },
    units::Measure,
};
use std::{rc::Rc, sync::Arc};
mod attach;
mod parse;
pub use attach::attach;
pub(crate) use attach::{Backdrop, Fill};
pub(super) use parse::Property;

/// Layers of one box. Real pages use a few.
const MAX_LAYERS: usize = 32;

#[derive(Clone)]
pub(super) enum Image {
    None,
    Url(Arc<str>),
    Gradient(Rc<gradient::Source>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Size<L> {
    #[default]
    Auto,
    Cover,
    Contain,
    Sides([Option<L>; 2]),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Tiling {
    #[default]
    Tile,
    Once,
    Space,
    Round,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Area {
    Border,
    Padding,
    Content,
    Text,
}

type List<T> = Option<Choice<Vec<T>>>;

/// The winning declarations, each with a list that repeats as needed.
#[derive(Clone, Default)]
pub(super) struct Draft {
    images: List<Image>,
    position: List<Position>,
    size: List<Size<Measure>>,
    repeat: List<[Tiling; 2]>,
    origin: List<Area>,
    clip: List<Area>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Art {
    Url(Arc<str>),
    Ramp(Arc<Ramp>),
}

/// One picture or gradient with everything that places it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Layer {
    pub art: Art,
    pub position: [Offset; 2],
    pub size: Size<Offset>,
    pub repeat: [Tiling; 2],
    pub origin: Area,
    pub clip: Area,
}

/// The layers of one box from top to bottom, and where the paint list keeps
/// them. A box whose pictures never arrived has no place there.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stack {
    pub layers: Arc<[Layer]>,
    pub at: Option<u32>,
}

impl Draft {
    /// Whether the background shows only through the text of the box.
    fn through_text(&self) -> bool {
        matches!(&self.clip, Some(Choice::Value(list)) if list.contains(&Area::Text))
    }

    /// Text that shows its background instead gets one color from it.
    pub fn text(&self, background: u32, current: u32, em: f64, rem: f64) -> Option<u32> {
        if !self.through_text() {
            return None;
        }
        let Some(Choice::Value(images)) = &self.images else {
            return (background & 255 != 0).then_some(background);
        };
        images.iter().find_map(|image| match image {
            Image::Gradient(source) => Some(source.resolve(current, em, rem).average()),
            _ => None,
        })
    }

    pub fn resolve(
        &self,
        output: &Computed,
        inherited: (Option<Linear>, Option<Stack>),
        rem: f64,
    ) -> (Option<Linear>, Option<Stack>) {
        let images = match &self.images {
            Some(Choice::Value(images)) if !self.through_text() => images,
            Some(Choice::Inherit) => return inherited,
            _ => return (None, None),
        };
        fn pick<T: Copy>(list: &List<T>, i: usize, initial: T) -> T {
            match list {
                Some(Choice::Value(list)) if !list.is_empty() => list[i % list.len()],
                _ => initial,
            }
        }
        let em = output.font.size;
        let layers: Vec<_> = images
            .iter()
            .enumerate()
            .filter_map(|(i, image)| {
                let art = match image {
                    Image::None => return None,
                    Image::Url(name) => Art::Url(name.clone()),
                    Image::Gradient(g) => Art::Ramp(Arc::new(g.resolve(output.color, em, rem))),
                };
                Some(Layer {
                    art,
                    position: pick(&self.position, i, Position::START).compute(em, rem),
                    size: match pick(&self.size, i, Size::Auto) {
                        Size::Auto => Size::Auto,
                        Size::Cover => Size::Cover,
                        Size::Contain => Size::Contain,
                        Size::Sides(sides) => {
                            Size::Sides(sides.map(|s| s.map(|m| Offset::new(m, em, rem))))
                        }
                    },
                    repeat: pick(&self.repeat, i, [Tiling::Tile; 2]),
                    origin: pick(&self.origin, i, Area::Padding),
                    clip: pick(&self.clip, i, Area::Border),
                })
            })
            .collect();
        // One fade over the whole box needs none of the machinery.
        if let [
            Layer {
                art: Art::Ramp(ramp),
                size: Size::Auto,
                clip: Area::Border,
                ..
            },
        ] = &layers[..]
            && let Some(line) = ramp.simple()
        {
            return (Some(line), None);
        }
        let stack = (!layers.is_empty()).then(|| Stack {
            layers: layers.into(),
            at: None,
        });
        (None, stack)
    }
}

impl Computed {
    pub fn gradient(&self) -> Option<Linear> {
        self.effects().and_then(|v| v.gradient)
    }

    pub(crate) fn backdrop(&self) -> Option<&Stack> {
        self.effects()?.backdrop.as_deref()
    }

    /// The picture this box is cut to, if any.
    pub(crate) fn stencil(&self) -> Option<&Stack> {
        self.effects()?.stencil.as_deref()
    }

    /// Whether anything besides one color lies behind the box.
    pub(crate) fn pictured(&self) -> bool {
        self.gradient().is_some() || self.backdrop().is_some()
    }

    /// The same box after its background moved to the page's canvas.
    pub(crate) fn without_background(&self) -> Self {
        let mut style = self.clone();
        style.background = 0;
        if let Some(effects) = style.effects_mut() {
            effects.gradient = None;
            effects.backdrop = None;
        }
        style
    }

    pub(crate) fn has_radius(&self) -> bool {
        self.effects().is_some_and(|v| v.radius.is_some())
    }
}
