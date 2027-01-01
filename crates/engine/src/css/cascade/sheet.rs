use super::{
    Rule, Rules, UNLAYERED,
    import::Import,
    media,
    source::{Source, sources},
    supports,
};
use crate::css::{
    Faces, InlinePolicy, View,
    selector::{self, List, Place, Selector, tree::Tree},
    token::{Token, Token::*, stylesheet, trim},
};
use crate::html::{Document, NodeId};
use std::cell::OnceCell;
use std::rc::Rc;

/// Everything a page's sheets contribute, in source order.
struct Sheets<'a, 't> {
    tree: &'t Tree<'t>,
    linked: &'t dyn Fn(&str) -> Option<&'a str>,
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
    /// Whether a block surrounds the text, where no import counts.
    nested: bool,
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
                    if let [AtKeyword(name), rest @ ..] = statement {
                        self.statement(name, rest, scope);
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

    fn statement(&mut self, name: &str, rest: &[Token<'a>], scope: &Scope<'a>) {
        if name.eq_ignore_ascii_case("layer") {
            // A statement only fixes the order of its names.
            for name in rest.split(|t| *t == Delim(',')) {
                self.layer(layer_name(trim(name), scope));
            }
        } else if name.eq_ignore_ascii_case("import")
            && !scope.nested
            && let Some(import) = Import::parse(rest)
        {
            self.has_media |= import.conditional();
            let mut inner = Scope {
                depth: scope.depth + 1,
                ..scope.clone()
            };
            if let Some(name) = &import.layer {
                let name = layer_name(name, scope);
                self.layer(name.clone());
                inner.layer = Some(name);
            }
            // INVARIANT: The depth ends sheets that import each other, and
            // the caller charges every repeated use of one.
            if import.applies(self.view)
                && inner.depth <= media::MAX_DEPTH
                && let Some(css) = (self.linked)(import.address)
            {
                self.append(css, &inner);
            }
        }
    }

    fn at_rule(&mut self, name: &str, query: &[Token<'a>], body: &'a str, scope: &Scope<'a>) {
        let mut inner = Scope {
            depth: scope.depth + 1,
            nested: true,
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
                nested: true,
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
        linked,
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
        nested: false,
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
