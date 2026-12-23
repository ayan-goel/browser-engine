//! Resolve both sides of each box before collapsing text. A later sibling
//! can remove a separator even after a padded inline has closed over it.
use super::*;
use crate::css::WhiteSpaceTrim;
use std::ops::Range;

#[derive(Default)]
pub(super) struct TextRanges(HashMap<NodeId, Range<usize>>);

impl TextRanges {
    pub fn collect(doc: &Document, styles: &HashMap<NodeId, Computed>) -> Self {
        let mut ranges = Self::default();
        // Avoid traversal storage entirely for documents without trim rules.
        if styles
            .values()
            .any(|s| s.white_space_trim() != WhiteSpaceTrim::default())
        {
            for from_end in [false, true] {
                let mut sweep = Sweep {
                    from_end,
                    ..Sweep::default()
                };
                sweep.walk(doc, styles, &mut ranges);
            }
        }
        ranges
    }

    pub fn visible<'a>(&self, id: NodeId, text: &'a str) -> &'a str {
        match self.0.get(&id) {
            // The two cuts can overlap on an all-whitespace node.
            Some(range) => &text[range.start.min(range.end)..range.end],
            None => text,
        }
    }
}

enum Visit {
    Enter(NodeId, WhiteSpace),
    Leave {
        barrier: bool,
        end_inner: bool,
        outer: bool,
    },
}

#[derive(Default)]
struct Sweep {
    from_end: bool,
    outer: bool,
    inline_inner: bool,
    block_inner: bool,
    pending: Vec<(NodeId, usize)>,
}

impl Sweep {
    fn walk(
        &mut self,
        doc: &Document,
        styles: &HashMap<NodeId, Computed>,
        ranges: &mut TextRanges,
    ) {
        let mut stack = vec![Visit::Enter(doc.root(), WhiteSpace::Normal)];
        while let Some(visit) = stack.pop() {
            let (id, mut mode) = match visit {
                Visit::Enter(id, mode) => (id, mode),
                Visit::Leave {
                    barrier,
                    end_inner,
                    outer,
                } => {
                    if barrier {
                        self.barrier();
                    }
                    if end_inner {
                        self.inline_inner = false;
                    }
                    self.outer |= outer;
                    continue;
                }
            };
            let Some(node) = doc.get(id) else { continue };
            match &node.kind {
                NodeKind::Document => {}
                NodeKind::Text(text) => {
                    self.text(id, text, mode, ranges);
                    continue;
                }
                NodeKind::Element { name, .. } => {
                    let Some(style) = styles.get(&id) else {
                        continue;
                    };
                    if style.display == Display::None {
                        continue;
                    }
                    mode = style.white_space();
                    if style.display != Display::Contents {
                        let trim = style.white_space_trim();
                        let outer = if self.from_end {
                            trim.before()
                        } else {
                            trim.after()
                        };
                        if matches!(name.as_str(), "img" | "br") {
                            self.barrier();
                            self.outer = outer;
                            continue;
                        }
                        let block = style.display.is_block() || style.display.is_atomic();
                        // A generated marker precedes the item's document text.
                        // Stop neighboring cuts there in either sweep, while
                        // retaining the item's own trimming of its text.
                        let marker = !block
                            && style.display.is_list_item()
                            && style.list_style_type != crate::css::ListStyleType::None;
                        if marker && !self.from_end {
                            self.barrier();
                        }
                        // Nested inner rules share the same leading run until
                        // content ends it. Only its outermost owner can close it.
                        let end_inner = trim.inner() && !self.inline_inner;
                        if block {
                            self.barrier();
                            self.block_inner = trim.inner();
                        } else {
                            self.inline_inner |= trim.inner();
                        }
                        stack.push(Visit::Leave {
                            barrier: block || (marker && self.from_end),
                            end_inner,
                            outer,
                        });
                    }
                }
                _ => continue,
            }
            let children = node.children.iter().map(|&child| Visit::Enter(child, mode));
            if self.from_end {
                stack.extend(children);
            } else {
                stack.extend(children.rev());
            }
        }
    }

    fn barrier(&mut self) {
        self.block_inner = false;
        self.inline_inner = false;
        self.outer = false;
        self.pending.clear();
    }

    fn text(&mut self, id: NodeId, text: &str, mode: WhiteSpace, ranges: &mut TextRanges) {
        if !(self.outer || self.inline_inner || self.block_inner) {
            return;
        }
        let len = text.len();
        let mut cut = 0;
        for n in 0..len {
            // Only ASCII document whitespace is removable, so every cut
            // remains a UTF-8 boundary even when walking backwards.
            let byte = text.as_bytes()[if self.from_end { len - 1 - n } else { n }];
            if !matches!(byte, b' ' | b'\t' | b'\n') {
                self.barrier();
                break;
            }
            self.outer &= mode.collapses() && !(mode.preserves_breaks() && byte == b'\n');
            if self.block_inner && byte == b'\n' {
                // A later LF makes all intervening whitespace disposable.
                // Until then it may be indentation on the content line.
                for (prior, size) in self.pending.drain(..) {
                    ranges.0.insert(prior, size..size);
                }
                cut = n + 1;
            } else if self.inline_inner || self.outer {
                cut = n + 1;
            }
        }
        if self.block_inner && cut < len {
            self.pending.push((id, len));
        }
        if cut > 0 {
            let range = ranges.0.entry(id).or_insert(0..len);
            if self.from_end {
                range.end = len - cut;
            } else {
                range.start = cut;
            }
        }
    }
}
