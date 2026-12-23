use super::*;
use crate::css::token::trim;

#[derive(Clone)]
pub(in crate::css) enum Palette {
    Shared(Choice<Color>),
    Sides(Box<[Choice<Color>; 4]>),
}

impl Palette {
    pub(super) fn parse(tokens: &[Token<'_>]) -> Option<Self> {
        if let Some(color) = Choice::parse(tokens, false, Color::parse) {
            return Some(Self::Shared(color));
        }
        let values = tokens
            .split(|v| *v == Space)
            .map(trim)
            .filter(|s| !s.is_empty())
            .take(5)
            .map(Color::parse)
            .collect::<Option<Vec<_>>>()?;
        // Expand in physical order only after every component has parsed.
        // Single-color defaults retain one choice and allocate no side array.
        let colors = match values.as_slice() {
            [a, b] => [a, b, a, b],
            [a, b, c] => [a, b, c, b],
            [a, b, c, d] => [a, b, c, d],
            _ => return None,
        };
        Some(Self::Sides(Box::new(colors.map(|c| Value(c.clone())))))
    }

    pub(super) fn set(&mut self, index: usize, choice: Choice<Color>) {
        if let Self::Shared(c) = self {
            *self = Self::Sides(Box::new(std::array::from_fn(|_| c.clone())));
        }
        if let Self::Sides(sides) = self {
            sides[index] = choice;
        }
    }

    pub(super) fn resolve(self, parent: &Computed, output: &Computed, rem: f64) -> Edges<u32> {
        let compute = |c: Color| c.resolve(output.color, output.font.size, rem);
        let sides = match self {
            Self::Shared(Inherit) => return parent.border_colors(),
            Self::Shared(c) => {
                return Edges::all(c.resolve(output.color, parent.border_color, compute));
            }
            Self::Sides(sides) => *sides,
        };
        let inherited = parent.border_colors();
        let mut parents = [
            inherited.top,
            inherited.right,
            inherited.bottom,
            inherited.left,
        ]
        .into_iter();
        sides
            .map(|choice| choice.resolve(output.color, parents.next().unwrap(), compute))
            .into()
    }
}

impl Computed {
    /// The legacy scalar field holds the top color when sides differ.
    pub fn border_colors(&self) -> Edges<u32> {
        self.effects()
            .and_then(|e| e.colors)
            .unwrap_or_else(|| Edges::all(self.border_color))
    }
}
