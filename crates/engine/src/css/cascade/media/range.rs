//! Comparisons written with signs.
use super::*;

/// `(400px <= width < 50em)` and its shorter forms.
pub(super) fn range(tokens: &[Token<'_>], view: View) -> Answer {
    let mut sides = vec![];
    let mut signs = vec![];
    let mut start = 0;
    let mut at = 0;
    while at < tokens.len() {
        if let Delim(sign @ ('<' | '>' | '=')) = tokens[at] {
            let inclusive = sign == '=' || tokens.get(at + 1) == Some(&Delim('='));
            sides.push(trim(&tokens[start..at]));
            signs.push((sign, inclusive));
            at += usize::from(sign != '=' && inclusive);
            start = at + 1;
        }
        at += 1;
    }
    sides.push(trim(&tokens[start..]));
    if !(2..=3).contains(&sides.len()) {
        return None;
    }
    let (at, name) = sides.iter().enumerate().find_map(|(i, side)| match side {
        [Name(name)] => Some((i, name.to_ascii_lowercase())),
        _ => None,
    })?;
    let actual = measure(&name, view)??;
    let mut answer = Some(true);
    for (i, &(sign, inclusive)) in signs.iter().enumerate() {
        let value = |side: usize| {
            if side == at {
                Some(actual)
            } else {
                quantity(&name, sides[side])
            }
        };
        let order = value(i)?.partial_cmp(&value(i + 1)?)?;
        let held = match order {
            Ordering::Equal => inclusive,
            Ordering::Less => sign == '<',
            Ordering::Greater => sign == '>',
        };
        answer = both(answer, Some(held));
    }
    answer
}
