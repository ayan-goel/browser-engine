use std::collections::HashSet;

use super::date;

pub(super) fn inert(name: &str, value: &str) -> bool {
    // The wire decoder has already enforced ASCII and stripped outer OWS.
    // Limit per-field parsing and temporary storage independently of framing.
    if value.is_empty() || value.len() > 256 {
        return false;
    }
    match name {
        "date" | "last-modified" | "expires" => date::valid(value),
        "age" => seconds(value),
        "etag" => entity_tag(value),
        "cache-control" => cache_control(value),
        "vary" => value.eq_ignore_ascii_case("accept-encoding"),
        "server" => match value.split_once('/') {
            Some((product, version)) => identifier(product) && identifier(version),
            None => identifier(value),
        },
        // INVARIANT: GET serialization never emits Referer, even on a
        // same-origin child request. Revisit before adding such a header.
        "referrer-policy" => matches!(
            value,
            "no-referrer" | "same-origin" | "strict-origin" | "strict-origin-when-cross-origin"
        ),
        _ => false,
    }
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

fn entity_tag(value: &str) -> bool {
    let tag = value.strip_prefix("W/").unwrap_or(value);
    tag.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .is_some_and(identifier)
}

// Keep deltas in the nonnegative i32 range. Reject overflow and excessively
// padded values instead of saturating them into an accepted duration.
fn seconds(value: &str) -> bool {
    value.len() <= 10 && value.bytes().all(|b| b.is_ascii_digit()) && value.parse::<i32>().is_ok()
}

fn cache_control(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    if value == "no-store" {
        return true;
    }
    let mut seen = HashSet::new();
    for directive in value.split(',').map(str::trim_ascii) {
        let name = match directive.split_once('=') {
            Some(("max-age", age)) if seconds(age) => "max-age",
            None if matches!(
                directive,
                "public" | "private" | "no-cache" | "must-revalidate" | "immutable"
            ) =>
            {
                directive
            }
            _ => return false,
        };
        if !seen.insert(name) {
            return false;
        }
    }
    // Never resolve contradictory instructions by choosing the last one.
    !(seen.contains("private") && seen.contains("public"))
}
