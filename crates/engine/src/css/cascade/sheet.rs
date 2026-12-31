use super::{Rule, Rules, UNLAYERED, media, supports};
use crate::css::{
    Faces, InlinePolicy, View,
    selector::{self, List, Place, Selector, tree::Tree},
    token::{Token, Token::*, stylesheet, trim},
};
use crate::html::{Document, NodeId, NodeKind};
use std::cell::OnceCell;
use std::rc::Rc;

/// Everything a page's sheets contribute, in source order.
struct Sheets<'a, 't> {
    tree: &'t Tree<'t>,
    rules: Vec<Rule<'a>>,
    arms: Vec<(Rc<Selector<'a>>, u32)>,
    faces: Faces,
    view: Option<View>,
    has_media: bool,
    /// Full names of the layers met so far. Later ones are stronger.
    layers: Vec<String>,
}

/// The conditions and rules around the text being read.
#[derive(Clone)]
struct Scope<'a> {
    depth: usize,
    layer: Option<String>,
    /// Selectors of the enclosing rule, whose own declarations may follow.
    parent: Option<List<'a>>,
}

impl<'a> Sheets<'a, '_> {
    fn append(&mut self, source: &'a str, scope: &Scope<'a>) {
        if scope.depth > media::MAX_DEPTH {
            return;
        }
        let tokens = stylesheet(source);
        let mut start = 0;
        for (i, token) in tokens.iter().enumerate() {
            match token {
                Delim('}') if trim(&tokens[start..i]).is_empty() => start = i + 1,
                Block(body) => {
                    let header = trim(&tokens[start..i]);
                    start = i + 1;
                    if let [AtKeyword(name), query @ ..] = header {
                        self.at_rule(&name.to_ascii_lowercase(), trim(query), body, scope);
                    } else {
                        self.style_rule(header, body, scope);
                    }
                }
                Delim(';') => {
                    let statement = trim(&tokens[start..i]);
                    if let [AtKeyword(name), names @ ..] = statement
                        && name.eq_ignore_ascii_case("layer")
                    {
                        // A statement only fixes the order of its names.
                        for name in names.split(|t| *t == Delim(',')) {
                            self.layer(layer_name(trim(name), scope));
                        }
                    }
                    if scope.parent.is_some()
                        || matches!(statement.first(), Some(Delim('@') | AtKeyword(_)))
                    {
                        start = i + 1;
                    }
                }
                _ => {}
            }
        }
    }

    fn at_rule(&mut self, name: &str, query: &[Token<'a>], body: &'a str, scope: &Scope<'a>) {
        let mut inner = Scope {
            depth: scope.depth + 1,
            ..scope.clone()
        };
        let applies = match name {
            "font-face" if query.is_empty() => {
                self.faces.register(body);
                false
            }
            "media" => {
                // A miss today can match after a resize. Descend in place so
                // ties still follow the original source order.
                self.has_media = true;
                self.view.is_some_and(|view| media::matches(query, view))
            }
            "supports" => supports::matches(query, self.tree, &self.faces),
            "layer" => {
                let name = layer_name(query, scope);
                self.layer(name.clone());
                inner.layer = Some(name);
                true
            }
            _ => false,
        };
        if applies {
            // Inside a rule, a condition may hold bare declarations.
            if let Some(parent) = &scope.parent {
                self.push(parent.clone(), body, &inner);
            }
            self.append(body, &inner);
        }
    }

    fn style_rule(&mut self, header: &[Token<'a>], body: &'a str, scope: &Scope<'a>) {
        // Declarations before a nested rule end at their last semicolon.
        let header = match (&scope.parent, header.iter().rposition(|t| *t == Delim(';'))) {
            (Some(_), Some(end)) => trim(&header[end + 1..]),
            _ => header,
        };
        let place = Place::new(self.tree, scope.parent.as_ref());
        let Some(selectors) = selector::list(header, place) else {
            return;
        };
        if selectors.is_empty() {
            return;
        }
        let list: List<'a> = selectors.into_iter().map(Rc::new).collect();
        self.push(list.clone(), body, scope);
        if body.contains('{') {
            let inner = Scope {
                depth: scope.depth + 1,
                layer: scope.layer.clone(),
                parent: Some(list),
            };
            self.append(body, &inner);
        }
    }

    fn push(&mut self, selectors: List<'a>, source: &'a str, scope: &Scope<'a>) {
        let layer = match &scope.layer {
            Some(name) => self.layer(name.clone()),
            None => UNLAYERED,
        };
        let rule = self.rules.len() as u32;
        self.rules.push(Rule {
            source,
            layer,
            body: OnceCell::new(),
        });
        self.arms
            .extend(selectors.iter().map(|arm| (arm.clone(), rule)));
    }

    /// The strength of a layer, which its first mention decides.
    fn layer(&mut self, name: String) -> u32 {
        let known = self.layers.iter().position(|n| *n == name);
        known.unwrap_or_else(|| {
            self.layers.push(name);
            self.layers.len() - 1
        }) as u32
    }
}

fn layer_name(tokens: &[Token<'_>], scope: &Scope<'_>) -> String {
    let mut full = scope.layer.clone().unwrap_or_default();
    // An unnamed layer is only itself. Two in one place still share a rank,
    // which source order then separates.
    full.push('/');
    for token in tokens {
        if let Name(part) = token {
            full.push('.');
            full.push_str(part);
        }
    }
    full
}

/// One place in the document that supplies rules.
enum Source<'a> {
    Inline(&'a str),
    Linked(&'a str),
}

/// The sheets that apply to this view, in document order. Discovery and
/// paint share this answer, so a page never fetches one it will not read.
fn sources<'a>(
    doc: &'a Document,
    elements: &[NodeId],
    policy: InlinePolicy,
    view: Option<View>,
) -> Vec<Source<'a>> {
    let mut found = Vec::new();
    for &id in elements {
        let node = doc.get(id).unwrap();
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        if !matches!(name.as_str(), "style" | "link")
            || attributes
                .get("type")
                .is_some_and(|s| !s.is_empty() && !s.trim().eq_ignore_ascii_case("text/css"))
        {
            continue;
        }
        let wanted = attributes.get("media").is_none_or(|query| {
            // Without a view, only a query that no width can fail holds.
            let any = View {
                width: 0.,
                height: None,
            };
            media::matches(&stylesheet(query), view.unwrap_or(any))
        });
        if !wanted {
            continue;
        }
        if name == "style" && !policy.block_elements {
            for child in &node.children {
                if let NodeKind::Text(css) = &doc.get(*child).unwrap().kind {
                    found.push(Source::Inline(css));
                }
            }
        } else if name == "link"
            && !attributes.contains_key("disabled")
            // The name-only loader cannot verify integrity metadata, even
            // for a cached sheet.
            && attributes
                .get("integrity")
                .is_none_or(|value| value.trim_ascii().is_empty())
            && let (Some(rel), Some(href)) = (attributes.get("rel"), attributes.get("href"))
        {
            let has = |word| {
                rel.split_ascii_whitespace()
                    .any(|s| s.eq_ignore_ascii_case(word))
            };
            if has("stylesheet") && !has("alternate") {
                found.push(Source::Linked(href));
            }
        }
    }
    found
}

/// References of the sheets that this view needs, before any is loaded.
pub(in crate::css) fn references<'a>(
    doc: &'a Document,
    elements: &[NodeId],
    policy: InlinePolicy,
    view: Option<View>,
) -> Vec<&'a str> {
    let linked = |source| match source {
        Source::Linked(href) => Some(href),
        Source::Inline(_) => None,
    };
    let sources = sources(doc, elements, policy, view);
    sources.into_iter().filter_map(linked).collect()
}

pub(in crate::css) fn stylesheets<'a>(
    doc: &'a Document,
    tree: &Tree<'_>,
    elements: &[NodeId],
    linked: &dyn Fn(&str) -> Option<&'a str>,
    policy: InlinePolicy,
    view: Option<View>,
) -> (Rules<'a>, bool) {
    let mut sheets = Sheets {
        tree,
        rules: Vec::new(),
        arms: Vec::new(),
        faces: Faces::default(),
        view,
        has_media: false,
        layers: Vec::new(),
    };
    sheets.faces.1 = doc.quirks() == crate::html::Quirks::Full;
    let scope = Scope {
        depth: 0,
        layer: None,
        parent: None,
    };
    for source in sources(doc, elements, policy, view) {
        let css = match source {
            Source::Inline(css) => Some(css),
            // Only the caller's table can supply bytes. A missing sheet
            // cannot block later ones.
            Source::Linked(href) => linked(href),
        };
        if let Some(css) = css {
            sheets.append(css, &scope);
        }
    }
    let rules = Rules::new(sheets.rules, sheets.arms, sheets.faces);
    (rules, sheets.has_media)
}
