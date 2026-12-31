//! Places among siblings, counted from either end and by kind of element.
use super::tree::{Element, Tree};

#[derive(Clone, Copy)]
pub(super) struct Nth {
    step: i32,
    offset: i32,
    from_end: bool,
    of_type: bool,
}

impl Nth {
    pub fn first(from_end: bool, of_type: bool) -> Self {
        Self {
            step: 0,
            offset: 1,
            from_end,
            of_type,
        }
    }

    /// The body of a functional form such as `:nth-child(2n + 1)`.
    pub fn parse(name: &str, body: &str) -> Option<Self> {
        let (from_end, of_type) = match name {
            "nth-child" => (false, false),
            "nth-last-child" => (true, false),
            "nth-of-type" => (false, true),
            "nth-last-of-type" => (true, true),
            _ => return None,
        };
        let (step, offset) = formula(body)?;
        Some(Self {
            step,
            offset,
            from_end,
            of_type,
        })
    }

    pub fn matches(self, tree: &Tree<'_>, element: &Element) -> bool {
        let index = self.place(tree, element);
        if self.step == 0 {
            return index == self.offset;
        }
        // The coefficient bound keeps this difference in range. Divisibility
        // alone would also accept negative values of n.
        let delta = index - self.offset;
        delta % self.step == 0 && delta / self.step >= 0
    }

    fn place(self, tree: &Tree<'_>, element: &Element) -> i32 {
        if !self.of_type && !self.from_end {
            return element.index as i32;
        }
        let mut place = 1;
        let mut at = *element;
        loop {
            let spot = if self.from_end {
                tree.next(&at)
            } else {
                at.previous
            };
            let Some(other) = tree.get(spot) else {
                return place;
            };
            at = *other;
            place += i32::from(!self.of_type || at.name == element.name);
        }
    }
}

fn integer(text: &str) -> Option<i32> {
    let number = text.parse::<i32>().ok()?;
    (number.unsigned_abs() <= 1_000_000).then_some(number)
}

fn formula(body: &str) -> Option<(i32, i32)> {
    // Parse the raw argument. Numeric tokens lose the difference between
    // integers, decimal fractions and exponent notation.
    if body.len() > 64 {
        return None;
    }
    let text = body.trim_ascii();
    if text.eq_ignore_ascii_case("odd") {
        return Some((2, 1));
    }
    if text.eq_ignore_ascii_case("even") {
        return Some((2, 0));
    }
    let Some((prefix, suffix)) = text.split_once(['n', 'N']) else {
        return Some((0, integer(text)?));
    };
    let step = match prefix {
        "" | "+" => 1,
        "-" => -1,
        value => integer(value)?,
    };
    let suffix = suffix.trim_ascii_start();
    if suffix.is_empty() {
        return Some((step, 0));
    }
    let digits = suffix.strip_prefix(['+', '-'])?.trim_ascii_start();
    if !digits.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let magnitude = integer(digits)?;
    let offset = if suffix.starts_with('-') {
        -magnitude
    } else {
        magnitude
    };
    Some((step, offset))
}
