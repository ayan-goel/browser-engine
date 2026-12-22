use std::collections::BTreeMap;

use super::{
    Document, NodeId, NodeKind, ParseError,
    token::{Token, Tokens},
};

type Attributes = BTreeMap<String, String>;

pub(super) fn build(mut source: Tokens<'_>) -> Result<Document, ParseError> {
    let document = Document::new()?;
    let mut tree = Builder {
        open: vec![document.root()],
        document,
        head_seen: false,
        body_started: false,
    };
    let mut skip_line_feed = false;
    loop {
        let token = source.next()?;
        let strip = skip_line_feed;
        skip_line_feed = false;
        match token {
            Token::Start(name, attributes) => {
                skip_line_feed = matches!(name.as_str(), "pre" | "textarea");
                tree.start(name, attributes)?;
            }
            Token::End(name) => match name.as_str() {
                "html" | "body" => {}
                _ => tree.close(&name),
            },
            Token::Text(mut text) => {
                if strip && text.starts_with('\n') {
                    text.remove(0);
                }
                if text.is_empty() {
                    continue;
                }
                if !tree.body_started && tree.open.len() <= 3 {
                    if text
                        .trim_matches(|c: char| c.is_ascii_whitespace())
                        .is_empty()
                    {
                        continue;
                    }
                    tree.ensure_body(Attributes::new())?;
                }
                tree.append(NodeKind::Text(text))?;
            }
            Token::Comment(comment) => {
                tree.append(NodeKind::Comment(comment))?;
            }
            Token::Doctype(name) if tree.open.len() == 1 => {
                tree.append(NodeKind::Doctype(name))?;
            }
            Token::Doctype(_) => {}
            Token::Eof => {
                tree.ensure_body(Attributes::new())?;
                return Ok(tree.document);
            }
        }
    }
}

struct Builder {
    open: Vec<NodeId>,
    document: Document,
    head_seen: bool,
    body_started: bool,
}

impl Builder {
    fn append(&mut self, kind: NodeKind) -> Result<NodeId, ParseError> {
        let parent = *self.open.last().expect("document root remains open");
        self.document.append(parent, kind)
    }

    fn element(&mut self, name: String, attributes: Attributes) -> Result<(), ParseError> {
        // Count implied ancestors, excluding the document root. Limiting
        // actual tree depth also bounds later recursive layout operations.
        if self.open.len() > super::MAX_DEPTH {
            return Err(ParseError::Limit("nesting"));
        }
        let void = matches!(
            name.as_str(),
            "area"
                | "base"
                | "br"
                | "col"
                | "embed"
                | "hr"
                | "img"
                | "input"
                | "link"
                | "meta"
                | "source"
                | "track"
                | "wbr"
        );
        let id = self.append(NodeKind::Element { name, attributes })?;
        if !void {
            self.open.push(id);
        }
        Ok(())
    }

    fn ensure_html(&mut self, attributes: Attributes) -> Result<(), ParseError> {
        if self.open.len() == 1 {
            self.element("html".to_owned(), attributes)?;
        }
        Ok(())
    }

    fn ensure_head(&mut self, attributes: Attributes) -> Result<(), ParseError> {
        if !self.head_seen {
            self.ensure_html(Attributes::new())?;
            self.element("head".to_owned(), attributes)?;
            self.head_seen = true;
        }
        Ok(())
    }

    fn ensure_body(&mut self, attributes: Attributes) -> Result<(), ParseError> {
        if !self.body_started {
            self.ensure_head(Attributes::new())?;
            // Body content ends the provisional head, even when its closing
            // tag was omitted. The html element remains open for the body.
            self.open.truncate(2);
            self.element("body".to_owned(), attributes)?;
            self.body_started = true;
        }
        Ok(())
    }

    fn start(&mut self, name: String, attributes: Attributes) -> Result<(), ParseError> {
        match name.as_str() {
            "html" => return self.ensure_html(attributes),
            "head" => return self.ensure_head(attributes),
            "body" => return self.ensure_body(attributes),
            "title" | "base" | "link" | "meta" | "style" | "script"
                if !self.body_started && (!self.head_seen || self.open.len() >= 3) =>
            {
                self.ensure_head(Attributes::new())?;
            }
            _ => self.ensure_body(Attributes::new())?,
        }
        if matches!(
            name.as_str(),
            "p" | "address"
                | "article"
                | "aside"
                | "blockquote"
                | "div"
                | "footer"
                | "form"
                | "header"
                | "h1"
                | "h2"
                | "h3"
                | "h4"
                | "h5"
                | "h6"
                | "hr"
                | "li"
                | "main"
                | "nav"
                | "ol"
                | "pre"
                | "section"
                | "table"
                | "ul"
        ) {
            self.close("p");
        }
        if name == "li" {
            self.close("li");
        }
        self.element(name, attributes)
    }

    fn close(&mut self, target: &str) {
        // Ignore stray end tags. Inner lists must never close an outer item.
        for index in (2..self.open.len()).rev() {
            let Some(NodeKind::Element { name, .. }) =
                self.document.get(self.open[index]).map(|node| &node.kind)
            else {
                continue;
            };
            if target == "li" && matches!(name.as_str(), "ol" | "ul") {
                break;
            }
            if name == target {
                self.open.truncate(index);
                break;
            }
        }
    }
}
