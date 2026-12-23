use super::*;

// Keep a single declaration at the shorthand's source position. A later
// longhand can replace any one choice before relative units resolve.
pub(in crate::css) struct Shorthand {
    size: Choice<Measure>,
    height: Choice<Height>,
    bold: Choice<bool>,
    italic: Choice<bool>,
    family: Choice<Family>,
}

impl Shorthand {
    pub(super) fn parse(tokens: &[Token<'_>], faces: &Faces) -> Option<TextProperty> {
        if let [Name(word)] = tokens {
            // In the unlayered author cascade both rollback keywords expose
            // UA styles, including the heading multiplier and code face.
            if rollback(word) {
                return Some(TextProperty::RevertFont);
            }
            let flag = Choice::parse(tokens, true, |_| None)?;
            return Some(TextProperty::Font(Self {
                size: Choice::parse(tokens, true, |_| None)?,
                height: Choice::parse(tokens, true, |_| None)?,
                bold: flag,
                italic: flag,
                family: Choice::parse(tokens, true, |_| None)?,
            }));
        }

        let mut rest = tokens;
        let mut bold = None;
        let mut italic = false;
        // A normal token can fill either unused slot. Defer its assignment
        // so both "normal italic" and "normal 600" remain possible.
        for _ in 0..2 {
            let [prefix, Space, tail @ ..] = rest else {
                break;
            };
            let one = std::slice::from_ref(prefix);
            if let Some(value) = keyword(one, "italic", "normal") {
                if value && italic {
                    return None;
                }
                italic |= value;
            } else if let Some(value) = weight(one) {
                if bold.replace(value).is_some() {
                    return None;
                }
            } else {
                break;
            }
            rest = trim(tail);
        }
        let (size, tail) = rest.split_at_checked(1)?;
        let size = Measure::nonnegative(size)?;
        let (height, families) = match trim(tail) {
            [Delim('/'), after @ ..] => {
                let (line, rest) = trim(after).split_at_checked(1)?;
                (Value(Height::parse(line)?), rest)
            }
            _ => (Initial, tail),
        };
        let [Space, names @ ..] = families else {
            return None;
        };
        // A recognized family must not hide a mixed CSS-wide keyword
        // in a later fallback. Quoted names are literal.
        if names.iter().any(reserved_family_name) {
            return None;
        }
        Some(TextProperty::Font(Self {
            size: Value(size),
            height,
            bold: Value(bold.unwrap_or(false)),
            italic: Value(italic),
            family: Value(faces.family(names)?),
        }))
    }

    pub(super) fn apply(&self, text: &mut Text) {
        // Check the query context before replacing even the first field.
        if text.accepts_height(&self.height) {
            text.size = self.size;
            text.height = self.height.clone();
            text.bold = self.bold;
            text.italic = self.italic;
            text.family = self.family;
        }
    }
}

fn rollback(word: &str) -> bool {
    word.eq_ignore_ascii_case("revert") || word.eq_ignore_ascii_case("revert-layer")
}

pub(super) fn reserved_family_name(token: &Token<'_>) -> bool {
    let Name(word) = token else { return false };
    word.eq_ignore_ascii_case("default")
        || rollback(word)
        || Choice::<bool>::parse(std::slice::from_ref(token), true, |_| None).is_some()
}

pub(super) fn weight(tokens: &[Token<'_>]) -> Option<bool> {
    match tokens {
        [Number(n, "")] if (1.0..=1000.).contains(n) => Some(*n >= 600.),
        _ => keyword(tokens, "bold", "normal"),
    }
}

impl Height {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        match tokens {
            [Name(s)] if s.eq_ignore_ascii_case("normal") => Some(Self::Normal),
            [Number(n, "")] if *n >= 0. => Some(Self::Factor(*n)),
            [Function(name, args)] if name.eq_ignore_ascii_case("calc") => {
                Calculation::parse(args).map(Self::Calc)
            }
            _ => Measure::nonnegative(tokens).map(Self::Length),
        }
    }
}
