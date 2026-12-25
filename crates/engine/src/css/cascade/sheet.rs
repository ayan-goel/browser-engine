use super::{Body, Faces, Rule, Rules, Selector, media};
use crate::css::{
    InlinePolicy,
    token::{Token::*, stylesheet, trim},
};
use crate::html::{Document, NodeId, NodeKind};

struct Sheets<'a> {
    rules: Vec<Rule<'a>>,
    faces: Faces,
    width: Option<f64>,
    has_media: bool,
}

impl<'a> Sheets<'a> {
    fn append(&mut self, source: &'a str, depth: usize) {
        let tokens = stylesheet(source);
        let mut start = 0;
        for (i, token) in tokens.iter().enumerate() {
            match token {
                Delim('}') if trim(&tokens[start..i]).is_empty() => start = i + 1,
                Block(body) => {
                    let header = trim(&tokens[start..i]);
                    start = i + 1;
                    if let [AtKeyword(name), query @ ..] = header {
                        if name.eq_ignore_ascii_case("font-face") && trim(query).is_empty() {
                            self.faces.register(body);
                        } else if name.eq_ignore_ascii_case("media") {
                            // A miss today can match after resize. Descend in place
                            // so ties still follow the original source order.
                            self.has_media = true;
                            if let Some(width) = self.width
                                && depth < media::MAX_DEPTH
                                && media::matches(query, width)
                            {
                                self.append(body, depth + 1);
                            }
                        }
                    } else if let Some(selectors) = Selector::list(header) {
                        self.rules.push(Rule {
                            selectors,
                            body: Body::Source(body),
                        });
                    }
                }
                Delim(';')
                    if matches!(
                        trim(&tokens[start..i]).first(),
                        Some(Delim('@') | AtKeyword(_))
                    ) =>
                {
                    start = i + 1;
                }
                _ => {}
            }
        }
    }
}

pub(in crate::css) fn stylesheets<'a>(
    doc: &'a Document,
    elements: &[NodeId],
    linked: &dyn Fn(&str) -> Option<&'a str>,
    policy: InlinePolicy,
    width: Option<f64>,
) -> (Rules<'a>, bool) {
    let mut sheets = Sheets {
        rules: Vec::new(),
        faces: Faces::default(),
        width,
        has_media: false,
    };
    sheets.faces.1 = doc.quirks() == crate::html::Quirks::Full;
    for &id in elements {
        let node = doc.get(id).unwrap();
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        if attributes
            .get("type")
            .is_some_and(|s| !s.is_empty() && !s.eq_ignore_ascii_case("text/css"))
            || attributes.get("media").is_some_and(|s| {
                !s.is_empty() && !s.eq_ignore_ascii_case("all") && !s.eq_ignore_ascii_case("screen")
            })
        {
            continue;
        }
        if name == "style" && !policy.block_elements {
            for child in &node.children {
                if let NodeKind::Text(css) = &doc.get(*child).unwrap().kind {
                    sheets.append(css, 0);
                }
            }
        } else if name == "link" && !attributes.contains_key("disabled") {
            // Discovery and paint share this check. The name-only loader
            // cannot verify integrity metadata, even for a cached sheet.
            if attributes
                .get("integrity")
                .is_some_and(|value| !value.trim_ascii().is_empty())
            {
                continue;
            }
            let Some(rel) = attributes.get("rel") else {
                continue;
            };
            let has = |word| {
                rel.split_ascii_whitespace()
                    .any(|s| s.eq_ignore_ascii_case(word))
            };
            if has("stylesheet") && !has("alternate") {
                // Only the caller's fixture table can supply bytes. CSS has
                // no URL loader and a missing sheet cannot block later sheets.
                if let Some(css) = attributes.get("href").and_then(|href| linked(href)) {
                    sheets.append(css, 0);
                }
            }
        }
    }
    sheets.finish()
}

impl<'a> Sheets<'a> {
    fn finish(self) -> (Rules<'a>, bool) {
        (Rules::new(self.rules, self.faces), self.has_media)
    }
}

#[test]
fn forward_font_references_reuse_the_rule_buffer() {
    let mut sheets = Sheets {
        rules: Vec::new(),
        faces: Faces::default(),
        width: Some(320.),
        has_media: false,
    };
    sheets.append("p{font-family:Later} @media screen {p{color:blue}}", 0);
    sheets.append(
        "@font-face{font-family:Later;src:url(bundled/fonts/LiberationMono-Regular.ttf)}",
        0,
    );
    // The old conversion collected two entries into a fresh vector. Retain
    // both the original allocation and its spare capacity through indexing.
    assert!(size_of::<Rule>() <= 6 * size_of::<usize>());
    let buffer = sheets.rules.as_ptr();
    let capacity = sheets.rules.capacity();
    let (rules, media) = sheets.finish();
    assert!(media);
    assert_eq!(rules.list.len(), 2);
    assert_eq!(rules.list[0].declarations().len(), 1);
    assert_eq!(rules.list.as_ptr(), buffer);
    assert_eq!(rules.list.capacity(), capacity);
}
