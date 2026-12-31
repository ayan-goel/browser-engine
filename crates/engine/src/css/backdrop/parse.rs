//! The grammar of every `background` and `mask` property.
mod value;
use super::*;
use value::{area, image, join, layers, list, repeat, size};

pub(in crate::css) struct Property {
    mask: bool,
    color: Option<Choice<Color>>,
    set: Set,
}

/// One property, or all of them at once.
enum Set {
    None,
    All(Box<Draft>),
    One(Box<Draft>),
    /// One axis of the position alone.
    Axis(usize, Choice<Vec<Axis>>),
}

/// Everything one layer of the shorthand can say.
struct Layered {
    image: Image,
    position: Position,
    size: Size<Measure>,
    repeat: [Tiling; 2],
    origin: Area,
    clip: Area,
    color: Option<Color>,
}

fn layer(tokens: &[Token<'_>], mask: bool) -> Option<Layered> {
    let mut out = Layered {
        image: Image::None,
        position: Position::START,
        size: Size::Auto,
        repeat: [Tiling::Tile; 2],
        origin: if mask { Area::Border } else { Area::Padding },
        clip: Area::Border,
        color: None,
    };
    let mut place = Vec::new();
    let mut sides = Vec::new();
    let mut tiles = Vec::new();
    let mut areas = Vec::new();
    let mut imaged = false;
    let mut sized = false;
    for token in tokens.iter().filter(|t| **t != Space) {
        let one = std::slice::from_ref(token);
        if *token == Delim('/') && !place.is_empty() && !sized {
            sized = true;
        } else if sized && sides.len() < 2 && (matches!(token, Number(..)) || size(one).is_some()) {
            sides.push(*token);
        } else if component(*token, true).is_some() || component(*token, false).is_some() {
            place.push(*token);
        } else if repeat(one).is_some() {
            tiles.push(*token);
        } else if let Some(area) = area(token) {
            areas.push(area);
        } else if matches!(token, Name(w) if ["scroll", "fixed", "local"]
            .iter()
            .chain(mask.then_some(&["alpha", "luminance", "match-source", "add"]).into_iter().flatten())
            .any(|key| w.eq_ignore_ascii_case(key)))
        {
        } else if let Some(color) = Color::parse(one).filter(|_| !mask) {
            if out.color.replace(color).is_some() {
                return None;
            }
        } else {
            if std::mem::replace(&mut imaged, true) {
                return None;
            }
            out.image = image(token)?;
        }
    }
    if !place.is_empty() {
        out.position = Position::parse(&join(&place))?;
    }
    if sized {
        out.size = size(&join(&sides))?;
    }
    if !tiles.is_empty() {
        out.repeat = repeat(&join(&tiles))?;
    }
    match areas[..] {
        [] => {}
        [Area::Text] => out.clip = Area::Text,
        [both] => (out.origin, out.clip) = (both, both),
        [origin, clip] => (out.origin, out.clip) = (origin, clip),
        _ => return None,
    }
    Some(out)
}

fn shorthand(tokens: &[Token<'_>], mask: bool) -> Option<(Option<Choice<Color>>, Draft)> {
    let choice = Choice::parse(tokens, false, |tokens| {
        let list: Option<Vec<_>> = layers(tokens)
            .map(|part| (!part.is_empty()).then(|| layer(part, mask))?)
            .collect();
        let list = list.filter(|list| list.len() <= MAX_LAYERS)?;
        // Only the last layer may name the color underneath them all.
        let early = list.iter().rev().skip(1).any(|l| l.color.is_some());
        (!early).then_some(list)
    })?;
    Some(match choice {
        Choice::Initial => (Some(Choice::Initial), Draft::default()),
        Choice::Inherit => (
            Some(Choice::Inherit),
            Draft {
                images: Some(Choice::Inherit),
                ..Draft::default()
            },
        ),
        Choice::Value(list) => {
            let color = list.last().and_then(|l| l.color.clone());
            let draft = Draft {
                images: list
                    .iter()
                    .any(|l| !matches!(l.image, Image::None))
                    .then(|| Choice::Value(list.iter().map(|l| l.image.clone()).collect())),
                position: Some(Choice::Value(list.iter().map(|l| l.position).collect())),
                size: Some(Choice::Value(list.iter().map(|l| l.size).collect())),
                repeat: Some(Choice::Value(list.iter().map(|l| l.repeat).collect())),
                origin: Some(Choice::Value(list.iter().map(|l| l.origin).collect())),
                clip: Some(Choice::Value(list.iter().map(|l| l.clip).collect())),
            };
            (Some(color.map_or(Choice::Initial, Choice::Value)), draft)
        }
    })
}

impl Property {
    pub fn parse(name: &str, tokens: &[Token<'_>]) -> Option<Self> {
        let (mask, field) = match name.strip_prefix("mask") {
            Some(field) => (true, field),
            None => (false, name.strip_prefix("background")?),
        };
        let mut color = None;
        let mut draft = Draft::default();
        let boxed = |part: &[Token<'_>]| match part {
            [token] => area(token),
            _ => None,
        };
        let set = match field {
            "" => {
                let (fill, draft) = shorthand(tokens, mask)?;
                color = fill;
                Set::All(Box::new(draft))
            }
            "-color" if !mask => {
                color = Some(Choice::parse(tokens, false, Color::parse)?);
                Set::None
            }
            "-position-x" | "-position-y" => {
                let axis = usize::from(field == "-position-y");
                let axes = Choice::parse(tokens, false, |tokens| {
                    let one = |part: &[Token<'_>]| match part {
                        [token] => component(*token, axis == 0),
                        // An inset from the far side.
                        [side, Space, by @ Number(..)] => {
                            let far = component(*side, axis == 0)?;
                            Some(far.inset(Measure::parse(*by)?))
                        }
                        _ => None,
                    };
                    layers(tokens).map(one).collect()
                })?;
                Set::Axis(axis, axes)
            }
            _ => {
                match field {
                    "-image" => {
                        draft.images = list(tokens, |t| image(t.first().filter(|_| t.len() == 1)?))?
                    }
                    "-position" => draft.position = list(tokens, Position::parse)?,
                    "-size" => draft.size = list(tokens, size)?,
                    "-repeat" => draft.repeat = list(tokens, repeat)?,
                    "-origin" => draft.origin = list(tokens, boxed)?,
                    "-clip" => draft.clip = list(tokens, boxed)?,
                    _ => return None,
                }
                Set::One(Box::new(draft))
            }
        };
        Some(Self {
            mask,
            color: color.filter(|_| !mask),
            set,
        })
    }

    pub fn apply(&self, style: &mut Specified) {
        if let Some(color) = &self.color {
            style.background = color.clone();
        }
        // Solid shorthand resets still clear an earlier image, but must not
        // allocate optional state on a plain background.
        let plain = match &self.set {
            Set::None => return,
            Set::All(draft) => draft.images.is_none(),
            _ => false,
        };
        if plain && style.visual.is_none() {
            return;
        }
        let visual = style.visual.get_or_insert_with(Default::default);
        let slot = if self.mask {
            &mut visual.stencil
        } else {
            &mut visual.backdrop
        };
        if plain {
            *slot = None;
            return;
        }
        let draft = slot.get_or_insert_with(Default::default);
        match &self.set {
            Set::None => {}
            Set::All(all) => draft.clone_from(all),
            Set::One(one) => {
                fn over<T: Clone>(slot: &mut List<T>, value: &List<T>) {
                    if value.is_some() {
                        slot.clone_from(value);
                    }
                }
                over(&mut draft.images, &one.images);
                over(&mut draft.position, &one.position);
                over(&mut draft.size, &one.size);
                over(&mut draft.repeat, &one.repeat);
                over(&mut draft.origin, &one.origin);
                over(&mut draft.clip, &one.clip);
            }
            Set::Axis(axis, values) => {
                let initial = vec![Position::START.0[*axis]];
                let values = match values {
                    Choice::Value(values) if !values.is_empty() => values,
                    _ => &initial,
                };
                let old = match draft.position.take() {
                    Some(Choice::Value(list)) if !list.is_empty() => list,
                    _ => vec![Position::START],
                };
                let count = old.len().max(values.len());
                let merged = (0..count).map(|i| {
                    let mut position = old[i % old.len()];
                    position.0[*axis] = values[i % values.len()];
                    position
                });
                draft.position = Some(Choice::Value(merged.collect()));
            }
        }
    }
}
