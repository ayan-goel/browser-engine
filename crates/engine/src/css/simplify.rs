//! Reduce arithmetic and window units before any property reads a value.
//! Each property then sees one number, or a sum in the one spelling that all
//! of them share. What cannot be reduced stays exactly as it was written.
mod sum;
mod value;
use super::{
    token::{
        Token::{self, *},
        tokenize, trim,
    },
    units,
    variables::{Component, tokens},
};

const MAX_DEPTH: usize = 32;

/// A linear combination of the units that layout can still resolve.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sum {
    number: f64,
    px: f64,
    em: f64,
    rem: f64,
    percent: f64,
    /// A plain number is not a length, even when it is zero.
    length: bool,
    /// Whether a percentage took part. One that cancels out still makes a
    /// height depend on its container.
    relative: bool,
}

/// A sum, or the smallest or largest of several.
#[derive(Clone, Debug)]
enum Value {
    One(Sum),
    Extreme { least: bool, of: Vec<Sum> },
    Clamp([Sum; 3]),
}

fn arguments(token: &Token<'_>, depth: usize) -> Option<Vec<Value>> {
    let split = |tokens: &[Token<'_>]| {
        tokens
            .split(|t| *t == Delim(','))
            .map(|part| sum(&mut trim(part), depth + 1))
            .collect()
    };
    match token {
        Function(_, body) | Group(body) => split(&tokenize(body)),
        Expanded(_, parts) => split(&tokens(parts)?),
        _ => None,
    }
}

fn sum(rest: &mut &[Token<'_>], depth: usize) -> Option<Value> {
    let mut total = product(rest, depth)?;
    while let [Space, ..] = rest {
        // Space on both sides keeps a signed number from joining the sum.
        let [Delim(sign @ ('+' | '-')), Space, after @ ..] = trim(rest) else {
            break;
        };
        *rest = trim(after);
        let next = product(rest, depth)?;
        total = total.plus(if *sign == '-' { next.times(-1.)? } else { next })?;
    }
    trim(rest).is_empty().then_some(total)
}

fn product(rest: &mut &[Token<'_>], depth: usize) -> Option<Value> {
    let mut total = atom(rest, depth)?;
    while let [Delim(sign @ ('*' | '/')), after @ ..] = trim(rest) {
        *rest = trim(after);
        let next = atom(rest, depth)?;
        total = match (sign, total.number(), next.number()) {
            ('*', _, Some(n)) => total.times(n)?,
            ('*', Some(n), _) => next.times(n)?,
            // Dividing directly keeps thirds of a whole exact.
            ('/', _, Some(n)) if n > 0. => total.each(|sum| Some(sum.map(|v| v / n)))?,
            ('/', _, Some(n)) if n < 0. => {
                total.times(-1.)?.each(|sum| Some(sum.map(|v| v / -n)))?
            }
            _ => return None,
        };
    }
    Some(total)
}

fn atom(rest: &mut &[Token<'_>], depth: usize) -> Option<Value> {
    if depth > MAX_DEPTH {
        return None;
    }
    let [token, after @ ..] = *rest else {
        return None;
    };
    *rest = after;
    let one = |n: f64| Some(Value::One(Sum::number(n)));
    match token {
        Number(n, unit) => Some(Value::One(Sum::parse(*n, unit)?)),
        Name(name) => match name.to_ascii_lowercase().as_str() {
            "pi" => one(std::f64::consts::PI),
            "e" => one(std::f64::consts::E),
            "infinity" => one(1e30),
            _ => None,
        },
        Group(_) => arguments(token, depth)?.pop(),
        Function(name, _) | Expanded(name, _) => function(name, token, depth),
        _ => None,
    }
}

fn function(name: &str, token: &Token<'_>, depth: usize) -> Option<Value> {
    let name = name.to_ascii_lowercase();
    if name == "env" {
        // Nothing covers any edge of this window.
        return Some(Value::One(Sum::parse(0., "px")?));
    }
    let mut args = arguments(token, depth)?;
    match (name.as_str(), args.len()) {
        ("" | "calc" | "-webkit-calc", 1) => args.pop(),
        ("min", 1..) => Value::extreme(true, args),
        ("max", 1..) => Value::extreme(false, args),
        ("clamp", 3) => {
            let [low, middle, high] = <[Value; 3]>::try_from(args).ok()?;
            let all = [low.clone(), middle.clone(), high.clone()];
            let upper = Value::extreme(true, vec![middle, high])?;
            match Value::extreme(false, vec![low, upper]) {
                Some(value @ Value::One(_)) => Some(value),
                // The lower bound wins, so the order of the three matters.
                _ => {
                    let sums = all.map(|value| match value {
                        Value::One(sum) => Some(sum),
                        _ => None,
                    });
                    let [Some(a), Some(b), Some(c)] = sums else {
                        return None;
                    };
                    Some(Value::Clamp([a, b, c]))
                }
            }
        }
        ("abs" | "sign" | "sqrt", 1) => {
            let Value::One(sum) = args.pop()? else {
                return None;
            };
            let (n, unit) = sum.single()?;
            match name.as_str() {
                "abs" => Some(Value::One(Sum::parse(n.abs(), unit)?)),
                "sign" if n == 0. => Some(Value::One(Sum::number(0.))),
                "sign" => Some(Value::One(Sum::number(n.signum()))),
                _ if unit.is_empty() => Some(Value::One(Sum::number(n.sqrt()))),
                _ => None,
            }
        }
        ("pow" | "mod" | "rem" | "round", 2) => {
            let [Value::One(a), Value::One(b)] = &args[..] else {
                return None;
            };
            let ((a, unit), (b, other)) = (a.single()?, b.single()?);
            let n = match name.as_str() {
                "pow" if unit.is_empty() && other.is_empty() => a.powf(b),
                _ if unit != other || b == 0. => return None,
                "round" => (a / b).round() * b,
                "mod" => a - (a / b).floor() * b,
                "rem" => a % b,
                _ => return None,
            };
            Some(Value::One(Sum::parse(n, unit)?))
        }
        _ => None,
    }
}

fn arithmetic(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "calc"
            | "-webkit-calc"
            | "min"
            | "max"
            | "clamp"
            | "abs"
            | "sign"
            | "sqrt"
            | "pow"
            | "mod"
            | "rem"
            | "round"
            | "env"
    )
}

/// Whether a function takes lengths that could be reduced on their own.
/// Colors evaluate their channels themselves and an address has none.
fn interesting(name: &str, body: &str) -> bool {
    let own = [
        "url", "rgb", "rgba", "hsl", "hsla", "var", "attr", "counter",
    ];
    !own.iter().any(|n| name.eq_ignore_ascii_case(n))
        && body
            .bytes()
            .any(|b| matches!(b | 32, b'v' | b'h' | b'x' | b'c' | b'l') || b == b'(')
}

fn reduce<'a>(token: &Token<'a>, depth: usize) -> Option<Component<'a>> {
    match token {
        Number(n, unit) => {
            units::replace(*n, unit).map(|(n, unit)| Component::Leaf(Number(n, unit)))
        }
        Function(name, _) | Expanded(name, _) if arithmetic(name) => {
            function(name, token, depth)?.component()
        }
        Function(name, body) if depth < MAX_DEPTH && interesting(name, body) => {
            let inner = tokenize(body);
            list(&inner, depth + 1).map(|parts| Component::Nested(name, parts))
        }
        Expanded(name, parts) if depth < MAX_DEPTH && interesting(name, "(") => {
            let inner = tokens(parts)?;
            list(&inner, depth + 1).map(|parts| Component::Nested(name, parts))
        }
        _ => None,
    }
}

fn list<'a>(input: &[Token<'a>], depth: usize) -> Option<Vec<Component<'a>>> {
    let mut changed = false;
    let parts = input
        .iter()
        .map(|token| {
            reduce(token, depth).map_or(Component::Leaf(*token), |part| {
                changed = true;
                part
            })
        })
        .collect();
    changed.then_some(parts)
}

/// The value with everything reducible reduced, or none if nothing was.
pub(super) fn simplify<'a>(input: &[Token<'a>]) -> Option<Vec<Component<'a>>> {
    list(input, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reduced(value: &str) -> String {
        fn text(parts: &[Component<'_>]) -> String {
            parts
                .iter()
                .map(|part| match part {
                    Component::Leaf(Number(n, unit)) => format!("{n}{unit}"),
                    Component::Leaf(Space) => " ".into(),
                    Component::Leaf(Delim(c)) => c.to_string(),
                    Component::Leaf(Name(name)) => (*name).into(),
                    Component::Nested(name, parts) => format!("{name}({})", text(parts)),
                    _ => "?".into(),
                })
                .collect()
        }
        units::within(Some((1000., Some(500.))), || {
            simplify(&tokenize(value)).map_or_else(|| "same".into(), |parts| text(&parts))
        })
    }

    #[test]
    fn arithmetic_reduces_to_one_number_or_a_plain_sum() {
        for (value, expected) in [
            ("50vw", "500px"),
            ("10VH auto", "50px auto"),
            ("calc(100vh - 64px)", "436px"),
            ("calc((1px + 2px) * 3)", "9px"),
            ("calc(-1 * 2rem)", "-2rem"),
            ("calc(100% / 3 * 3)", "100%"),
            ("calc(1rem + 100% - 2 * 4px)", "calc(100% - 8px + 1rem)"),
            ("calc(1.5 / 3)", "0.5"),
            ("min(10px, 1vw)", "10px"),
            ("min(100%, 1200px)", "min(100%,1200px)"),
            ("calc(min(100%, 90px) - 10px)", "min(100% - 10px,80px)"),
            ("calc(-1 * max(1em, 2px))", "min(-1em,-2px)"),
            ("clamp(1px, 5px, 3px)", "3px"),
            ("clamp(9px, 5px, 3px)", "9px"),
            ("clamp(1rem, 2vw, 3rem)", "clamp(1rem,20px,3rem)"),
            ("max(env(safe-area-inset-left, 9px), 4px)", "4px"),
            ("translate(calc(1px + 1px), 5px)", "translate(2px,?5px)"),
            ("round(7px, 5px) mod(7, 5)", "5px 2"),
        ] {
            let expected = expected.replace('?', " ");
            assert_eq!(reduced(value), expected, "{value}");
        }
        for value in [
            "10px auto",
            "calc(1px + 1)",
            "calc(1px * 1px)",
            "calc(1px / 0)",
            "calc(1px+1px)",
            "calc()",
            "min()",
            "calc(1px + 5cqw)",
            "url(a(1vw).png)",
            "foo(1px, bar)",
        ] {
            assert_eq!(reduced(value), "same", "{value}");
        }
    }
}
