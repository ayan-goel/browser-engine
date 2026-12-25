use engine::html::{Document, NodeId, NodeKind};
use engine::image::{DecodeError, Images};
use engine::styled::Picture;

const SHEET: &str = include_str!("../../../../tests/fixtures/color.css");
const ASSETS: [(&str, &[u8]); 3] = [
    (
        "pattern.png",
        include_bytes!("../../../../tests/fixtures/pattern.png"),
    ),
    (
        "pattern.jpg",
        include_bytes!("../../../../tests/fixtures/pattern.jpg"),
    ),
    (
        "pattern.gif",
        include_bytes!("../../../../tests/fixtures/pattern.gif"),
    ),
];

pub struct Fixture {
    pub html: String,
    pub nodes: usize,
    pub elements: usize,
    pub links: usize,
    pub rows: Option<usize>,
    pub color: bool,
}

impl Fixture {
    pub fn load(name: &str) -> Result<Self, &'static str> {
        // Only these literals can select inputs. No path, URL or unbounded
        // repetition count from the command line reaches the engine.
        // The Standard drops the line breaks after the doctype and <html>, so
        // these node counts exclude two text nodes that earlier builds kept.
        let (html, nodes, elements, links) = match name {
            "index" => (
                include_str!("../../../../tests/fixtures/index.html"),
                108,
                42,
                6,
            ),
            "guide" => (
                include_str!("../../../../tests/fixtures/guide.html"),
                55,
                22,
                2,
            ),
            "color" => (
                include_str!("../../../../tests/fixtures/color.html"),
                90,
                36,
                1,
            ),
            "1000" | "10000" | "100000" => return Ok(Self::generated(name.parse().unwrap())),
            _ => return Err("expected index, guide, color, 1000, 10000 or 100000"),
        };
        Ok(Self {
            html: html.to_owned(),
            nodes,
            elements,
            links,
            rows: None,
            color: name == "color",
        })
    }

    fn generated(nodes: usize) -> Self {
        // Document, html, head, style, CSS text and body consume six slots.
        // A flat element/text pair per row keeps depth and token size constant.
        let rows = (nodes - 6) / 2;
        let mut html = String::from(
            "<style>body{margin:0}div{line-height:20px;background-color:#ccddff}</style>",
        );
        html.push_str(&"<div>x</div>".repeat(rows));
        Self {
            html,
            nodes,
            elements: rows + 4,
            links: 0,
            rows: Some(rows),
            color: false,
        }
    }

    pub fn sheet(&self, href: &str) -> Option<&'static str> {
        (self.color && href == "./color.css").then_some(SHEET)
    }

    pub fn resource_bytes(&self) -> usize {
        if self.color {
            SHEET.len() + ASSETS.iter().map(|(_, bytes)| bytes.len()).sum::<usize>()
        } else {
            0
        }
    }

    pub fn images(&self) -> Result<Images, DecodeError> {
        let mut images = Images::default();
        if self.color {
            for (_, bytes) in ASSETS {
                images.decode(bytes)?;
            }
        }
        Ok(images)
    }
}

pub fn picture(doc: &Document, images: &Images, id: NodeId) -> Option<Picture> {
    let NodeKind::Element { attributes, .. } = &doc.get(id)?.kind else {
        return None;
    };
    let src = attributes.get("src")?;
    let index = ASSETS.iter().position(|(name, _)| src == name)?;
    let image = images.get(index)?;
    Some(Picture {
        index,
        width: image.width,
        height: image.height,
    })
}

pub fn nodes(doc: &Document, descend: impl Fn(NodeId) -> bool) -> usize {
    let mut count = 0;
    let mut pending = vec![doc.root()];
    while let Some(id) = pending.pop() {
        count += 1;
        if descend(id) {
            pending.extend_from_slice(&doc.get(id).unwrap().children);
        }
    }
    count
}
