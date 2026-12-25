use super::{
    Computed,
    color::Color,
    declaration::{
        Choice::{self, *},
        Specified,
    },
    token::{
        Token::{self, *},
        escaped, tokenize, trim,
    },
    variables,
};

/// Straight RGBA8 endpoints in increasing screen coordinate order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Linear {
    pub start: u32,
    pub end: u32,
    pub horizontal: bool,
}

#[derive(Clone)]
pub(super) struct Stops {
    start: Color,
    end: Color,
    horizontal: bool,
}

fn direction(input: &[Token<'_>]) -> Option<(bool, bool)> {
    match input {
        [Name(to), Space, Name(side)] if to.eq_ignore_ascii_case("to") => {
            ["bottom", "left", "top", "right"]
                .iter()
                .position(|s| side.eq_ignore_ascii_case(s))
                .map(|i| (i % 2 == 1, i == 1 || i == 2))
        }
        [Number(angle, unit)]
            if unit.eq_ignore_ascii_case("deg") || (*angle == 0. && unit.is_empty()) =>
        {
            match angle.rem_euclid(360.) {
                0. => Some((false, true)),
                90. => Some((true, false)),
                180. => Some((false, false)),
                270. => Some((true, true)),
                _ => None,
            }
        }
        _ => None,
    }
}

fn stop(tokens: &[Token<'_>], position: f64) -> Option<Color> {
    match trim(tokens) {
        [color, Space, Number(p, "%")] if *p == position => {
            Color::parse(std::slice::from_ref(color))
        }
        value => Color::parse(value),
    }
}

fn linear(tokens: &[Token<'_>]) -> Option<Stops> {
    let mut parts = tokens.split(|t| *t == Delim(','));
    let a = parts.next()?;
    let b = parts.next()?;
    let (first, last, (horizontal, reverse)) = match parts.next() {
        None => (a, b, (false, false)),
        Some(c) if parts.next().is_none() => (b, c, direction(trim(a))?),
        _ => return None,
    };
    let mut start = stop(first, 0.)?;
    let mut end = stop(last, 100.)?;
    if reverse {
        std::mem::swap(&mut start, &mut end);
    }
    Some(Stops {
        start,
        end,
        horizontal,
    })
}

fn image(tokens: &[Token<'_>]) -> Option<Option<Stops>> {
    match tokens {
        [Name(s)] if s.eq_ignore_ascii_case("none") => Some(None),
        // Bound the additional tokenizer independently of the document.
        // Expanded values already passed the custom component limits.
        [Function(name, body)]
            if escaped::matches(name, "linear-gradient")
                && body.len() <= super::calc::MAX_BYTES =>
        {
            linear(&tokenize(body)).map(Some)
        }
        [Expanded(name, args)] if escaped::matches(name, "linear-gradient") => {
            linear(&variables::tokens(args)?).map(Some)
        }
        _ => None,
    }
}

pub(super) struct Background {
    color: Option<Choice<Color>>,
    image: Option<Choice<Option<Stops>>>,
}

impl Background {
    pub(super) fn parse(name: &str, values: &[Token<'_>]) -> Option<Self> {
        if name == "background-color" {
            return Some(Self {
                color: Some(Choice::parse(values, false, Color::parse)?),
                image: None,
            });
        }
        if name == "background-image" {
            return Some(Self {
                color: None,
                image: Some(Choice::parse(values, false, image)?),
            });
        }
        // The shorthand sets both longhands at one priority. A later
        // background-color must leave a previously chosen image intact.
        let layer = Choice::parse(values, false, |input| {
            let mut fill = None;
            let mut paint = None;
            for part in input.split(|t| *t == Space).filter(|p| !p.is_empty()) {
                if let Some(c) = Color::parse(part) {
                    if fill.replace(c).is_some() {
                        return None;
                    }
                } else if paint.replace(image(part)?).is_some() {
                    return None;
                }
            }
            (fill.is_some() || paint.is_some()).then_some((fill, paint))
        })?;
        let (color, image) = match layer {
            Initial => (Initial, Initial),
            Inherit => (Inherit, Inherit),
            Value((c, i)) => (c.map_or(Initial, Value), i.map_or(Initial, Value)),
        };
        Some(Self {
            color: Some(color),
            image: Some(image),
        })
    }

    pub(super) fn apply(&self, style: &mut Specified) {
        if let Some(color) = &self.color {
            style.background = color.clone();
        }
        if let Some(image) = &self.image {
            // Solid shorthand resets still clear an earlier image, but
            // must not allocate optional state on a plain background.
            if style.visual.is_some() || matches!(image, Inherit | Value(Some(_))) {
                style.visual.get_or_insert_with(Default::default).image = image.clone();
            }
        }
    }
}

impl Stops {
    pub(super) fn resolve(self, output: &Computed, rem: f64) -> Linear {
        let color = |c: Color| c.resolve(output.color, output.font.size, rem);
        Linear {
            start: color(self.start),
            end: color(self.end),
            horizontal: self.horizontal,
        }
    }
}

impl Computed {
    pub fn gradient(&self) -> Option<Linear> {
        self.effects().and_then(|v| v.gradient)
    }

    /// The same box after its background moved to the page's canvas.
    pub(crate) fn without_background(&self) -> Self {
        let mut style = self.clone();
        style.background = 0;
        if let Some(effects) = style.effects_mut() {
            effects.gradient = None;
        }
        style
    }

    pub(crate) fn has_radius(&self) -> bool {
        self.effects().is_some_and(|v| v.radius.is_some())
    }
}
