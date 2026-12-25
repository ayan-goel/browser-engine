//! Tokens inside SVG and MathML. Their elements never act as the HTML
//! element of the same name, so a drawing's `script`, `style`, `title` or
//! `a` stays out of scripts, style sheets, page titles and links.
use super::{Tag::*, *};
use crate::html::MAX_DEPTH;

/// MathML that holds text for a reader has boxes. The source annotation
/// repeats a formula in another notation, and any name that HTML also uses
/// would bring that element's behavior with it.
fn boxless(tag: Tag, name: &str) -> bool {
    tag != Other || matches!(name, "annotation" | "annotation-xml" | "svg" | "math")
}

impl Builder {
    /// Whether the open element reads its content as foreign.
    pub(super) fn in_foreign(&self) -> bool {
        self.current().is_some_and(Tag::foreign)
    }

    /// Whether foreign rules apply to this token. Integration points hand
    /// text and most start tags back to HTML.
    pub(super) fn is_foreign(&self, token: &Token) -> bool {
        let Some(tag) = self.current().filter(|tag| tag.foreign()) else {
            return false;
        };
        match token {
            Token::Eof => false,
            Token::Start(name, _) => match tag {
                HtmlPoint => false,
                MathText => matches!(name.as_str(), "mglyph" | "malignmark"),
                MathXml => name != "svg",
                _ => true,
            },
            Token::Text(_) => !matches!(tag, HtmlPoint | MathText),
            _ => true,
        }
    }

    pub(super) fn foreign(&mut self, token: Token) -> Result<(), ParseError> {
        match token {
            Token::Start(name, attributes) => self.start_foreign(name, attributes),
            Token::End(name) => self.end_foreign(name),
            Token::Text(mut text) if !text.is_empty() => {
                self.dispatch(|tree| tree.insert_text(std::mem::take(&mut text)))
            }
            Token::Comment(text) => self.comment(text),
            _ => Ok(()),
        }
    }

    fn start_foreign(&mut self, name: String, attributes: Attributes) -> Result<(), ParseError> {
        let leaves = names::breaks_out(&name)
            || name == "font"
                && ["color", "face", "size"]
                    .iter()
                    .any(|key| attributes.contains_key(*key));
        if leaves {
            self.leave_foreign();
            let mut token = Start::new(name, attributes);
            return self.dispatch(|tree| tree.start(&mut token));
        }
        let svg = !matches!(self.current(), Some(MathOther | MathText | MathXml));
        let mut token = Start {
            tag: Other,
            name,
            attributes,
        };
        self.dispatch(|tree| tree.insert_foreign(&mut token, svg))
    }

    /// Close down to the nearest element that HTML may continue in.
    fn leave_foreign(&mut self) {
        while self.open.len() > 1
            && self
                .current()
                .is_some_and(|tag| matches!(tag, SvgOther | MathOther | MathXml))
        {
            self.steps += 1;
            self.pop();
        }
    }

    fn insert_foreign(&mut self, token: &mut Start, svg: bool) -> Step {
        let html = Tag::of(&token.name);
        names::attributes(&mut token.attributes, svg);
        token.tag = if svg {
            names::element(&mut token.name);
            match token.name.as_str() {
                "foreignObject" | "desc" | "title" => HtmlPoint,
                _ => SvgOther,
            }
        } else {
            match token.name.as_str() {
                "mi" | "mo" | "mn" | "ms" | "mtext" => MathText,
                "annotation-xml" => match token.attributes.get("encoding") {
                    Some(kind)
                        if kind.eq_ignore_ascii_case("text/html")
                            || kind.eq_ignore_ascii_case("application/xhtml+xml") =>
                    {
                        HtmlPoint
                    }
                    _ => MathXml,
                },
                _ => MathOther,
            }
        };
        if !svg && !boxless(html, &token.name) {
            if self.self_closing {
                self.insert_void(token)?;
            } else {
                self.insert(token)?;
            }
            return Ok(Done);
        }
        // Nothing below paints or is styled, so a deep drawing need not
        // refuse the page. Past the limit its elements stand side by side.
        let place = self.here();
        if place.depth > MAX_DEPTH {
            return Ok(Done);
        }
        let entry = self.insert_kind(
            NodeKind::Foreign {
                name: std::mem::take(&mut token.name),
                attributes: std::mem::take(&mut token.attributes),
            },
            token.tag,
        )?;
        if !self.self_closing && entry.depth < MAX_DEPTH && self.open.len() < MAX_DEPTH {
            self.open.push(entry);
        }
        Ok(Done)
    }

    fn end_foreign(&mut self, name: String) -> Result<(), ParseError> {
        let tag = Tag::of(&name);
        if matches!(tag, Br | P) {
            self.leave_foreign();
            return self.dispatch(|tree| tree.end(tag, &name));
        }
        for at in (1..self.open.len()).rev() {
            self.steps += 1;
            let entry = self.open[at];
            if !entry.tag.foreign() {
                if entry.tag == Template && name != "template" {
                    return Ok(());
                }
                break;
            }
            let same = matches!(self.document.get(entry.id).map(|node| &node.kind),
                Some(NodeKind::Element { name: known, .. } | NodeKind::Foreign { name: known, .. })
                    if known.eq_ignore_ascii_case(&name));
            if same {
                self.open.truncate(at);
                return Ok(());
            }
        }
        self.dispatch(|tree| tree.end(tag, &name))
    }
}
