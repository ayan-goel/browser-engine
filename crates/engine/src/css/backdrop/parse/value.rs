//! The value of each single property.
use super::*;

pub(super) fn layers<'t, 'a>(tokens: &'t [Token<'a>]) -> impl Iterator<Item = &'t [Token<'a>]> {
    tokens.split(|t| *t == Delim(',')).map(trim)
}

/// A comma-separated list in which every entry has to parse.
pub(super) fn list<T>(
    tokens: &[Token<'_>],
    parse: impl Fn(&[Token<'_>]) -> Option<T>,
) -> Option<Option<Choice<Vec<T>>>> {
    let choice = Choice::parse(tokens, false, |tokens| {
        let list: Option<Vec<_>> = layers(tokens).map(parse).collect();
        list.filter(|list| list.len() <= MAX_LAYERS)
    })?;
    Some(Some(choice))
}

/// The address in `url()`, with or without quotes.
pub(super) fn address(token: &Token<'_>) -> Option<Arc<str>> {
    let Function(name, body) = token else {
        return None;
    };
    if !escaped::matches(name, "url") {
        return None;
    }
    let body = body.trim_ascii();
    let quoted = ['"', '\''].iter().find_map(|q| {
        let rest = body.strip_prefix(*q)?;
        rest.strip_suffix(*q)
    });
    let text = quoted.unwrap_or(body);
    if !text.contains('\\') {
        return Some(text.into());
    }
    // An escaped character stands for itself, an escaped newline for none.
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(tail) = rest.strip_prefix("\\\n") {
            rest = tail;
        } else {
            out.push(escaped::next(&mut rest)?);
        }
    }
    out.push_str(rest);
    Some(out.into())
}

pub(super) fn image(token: &Token<'_>) -> Option<Image> {
    if let Name(word) = token {
        return word.eq_ignore_ascii_case("none").then_some(Image::None);
    }
    if let Some(name) = address(token) {
        return Some(Image::Url(name));
    }
    if let Some(source) = gradient::Source::parse(token) {
        return Some(Image::Gradient(Rc::new(source)));
    }
    let (name, args) = gradient::arguments(token)?;
    if !["image-set", "-webkit-image-set"]
        .iter()
        .any(|key| escaped::matches(name, key))
    {
        return None;
    }
    // The first choice is the smallest one a page expects to be enough.
    args.iter().find_map(|token| match token {
        Quoted(text) => Some(Image::Url((*text).into())),
        token => address(token).map(Image::Url),
    })
}

pub(super) fn size(tokens: &[Token<'_>]) -> Option<Size<Measure>> {
    if let [Name(word)] = tokens {
        match word.to_ascii_lowercase().as_str() {
            "cover" => return Some(Size::Cover),
            "contain" => return Some(Size::Contain),
            _ => {}
        }
    }
    let mut sides = [None; 2];
    let mut parts = tokens.iter().filter(|t| **t != Space);
    let mut any = false;
    for side in &mut sides {
        match parts.next() {
            Some(Name(word)) if word.eq_ignore_ascii_case("auto") => {}
            Some(token) => *side = Some(Measure::nonnegative(&[*token])?),
            None => break,
        }
        any = true;
    }
    (any && parts.next().is_none()).then_some(match sides {
        [None, None] => Size::Auto,
        sides => Size::Sides(sides),
    })
}

pub(super) fn repeat(tokens: &[Token<'_>]) -> Option<[Tiling; 2]> {
    let one = |token: &Token<'_>| {
        let Name(word) = token else { return None };
        Some(match word.to_ascii_lowercase().as_str() {
            "repeat" => [Tiling::Tile; 2],
            "no-repeat" => [Tiling::Once; 2],
            "space" => [Tiling::Space; 2],
            "round" => [Tiling::Round; 2],
            "repeat-x" => [Tiling::Tile, Tiling::Once],
            "repeat-y" => [Tiling::Once, Tiling::Tile],
            _ => return None,
        })
    };
    match tokens {
        [a] => one(a),
        [a, Space, b] => {
            let (a, b) = (one(a)?, one(b)?);
            (a[0] == a[1] && b[0] == b[1]).then_some([a[0], b[0]])
        }
        _ => None,
    }
}

pub(super) fn area(token: &Token<'_>) -> Option<Area> {
    let Name(word) = token else { return None };
    Some(match word.to_ascii_lowercase().as_str() {
        "border-box" | "fill-box" | "stroke-box" | "view-box" | "no-clip" => Area::Border,
        "padding-box" => Area::Padding,
        "content-box" => Area::Content,
        "text" => Area::Text,
        _ => return None,
    })
}

pub(super) fn join<'a>(tokens: &[Token<'a>]) -> Vec<Token<'a>> {
    let mut out = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if i > 0 {
            out.push(Space);
        }
        out.push(*token);
    }
    out
}
