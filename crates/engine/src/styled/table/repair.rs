//! CSS 2.2 §17.2.1. Group maximal runs of improper children at each
//! structural level. Descend into cell contents only via the work list.
use super::*;

impl<'a> Entry<'a> {
    pub(super) fn children(self, input: &Input<'a>) -> Vec<Self> {
        let mut out = Vec::new();
        let mut stack = vec![self];
        while let Some(parent) = stack.pop() {
            if parent.id != self.id {
                match &input.doc.get(parent.id).unwrap().kind {
                    NodeKind::Element { .. } => {
                        match input.styles.get(&parent.id).map(|s| s.display) {
                            None | Some(Display::None) => continue,
                            Some(Display::Contents) => {}
                            _ => {
                                out.push(parent);
                                continue;
                            }
                        }
                    }
                    NodeKind::Text(_) => {
                        out.push(parent);
                        continue;
                    }
                    _ => continue,
                }
            }
            let inherited = input.styles.get(&parent.id).unwrap_or(parent.inherited);
            for &id in input.doc.get(parent.id).unwrap().children.iter().rev() {
                let link = input
                    .plan
                    .as_ref()
                    .unwrap()
                    .links
                    .get(&id)
                    .copied()
                    .or(parent.link);
                stack.push(Self {
                    id,
                    inherited,
                    link,
                });
            }
        }
        out
    }

    fn cell(self, input: &Input<'a>) -> Cell<'a> {
        let owner = self.owner(input);
        Cell {
            owner: Some(owner),
            parent: owner.style,
            content: self.children(input),
        }
    }

    fn space(self, input: &Input<'a>) -> bool {
        let NodeKind::Text(text) = &input.doc.get(self.id).unwrap().kind else {
            return false;
        };
        let text = input.trimmed.visible(self.id, text);
        let mode = self.inherited.white_space();
        text.is_empty()
            || mode.collapses()
                && !(mode.preserves_breaks() && text.contains('\n'))
                && text.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\n'))
    }

    fn internal(self, input: &Input<'a>) -> bool {
        self.role(input)
            .is_some_and(|d| d.is_table() && !d.is_table_wrapper())
    }
}

pub(super) fn collect<'a>(
    input: &Input<'a>,
    skip: &mut HashSet<NodeId>,
) -> Vec<(NodeId, Grid<'a>)> {
    let mut grids = Vec::new();
    let root = Entry {
        id: input.doc.root(),
        inherited: input.root,
        link: None,
    };
    let mut work = vec![(false, root.children(input))];
    while let Some((inline_parent, siblings)) = work.pop() {
        let mut rest = &siblings[..];
        while let Some((&entry, tail)) = rest.split_first() {
            rest = tail;
            let role = entry.role(input);
            let (owner, inline, content) = if role.is_some_and(Display::is_table_wrapper) {
                (
                    entry.owner(input),
                    role.is_some_and(Display::is_inline),
                    entry.children(input),
                )
            } else if entry.internal(input) {
                // A single anonymous wrapper consumes adjacent orphan roles,
                // even across boxless ancestors. Leave trailing spaces outside.
                let mut count = 0;
                for (i, e) in tail.iter().enumerate() {
                    if e.internal(input) {
                        count = i + 1;
                    } else if !e.space(input) {
                        break;
                    }
                }
                skip.extend(tail[..count].iter().map(|e| e.id));
                rest = &tail[count..];
                let mut content = vec![entry];
                content.extend_from_slice(&tail[..count]);
                (
                    Owner {
                        style: input.root,
                        anchor: None,
                        link: None,
                    },
                    inline_parent,
                    content,
                )
            } else {
                if !input.doc.get(entry.id).unwrap().children.is_empty() {
                    let inline = role.is_some_and(|d| d.is_inline() && !d.is_atomic());
                    work.push((inline, entry.children(input)));
                }
                continue;
            };
            let mut declared = columns::Columns::default();
            let mut captions = Vec::new();
            let groups = groups(input, &content, &mut declared, &mut captions);
            let cells = groups.iter().flat_map(|g| &g.rows).flat_map(|r| &r.cells);
            for cell in cells.chain(&captions) {
                if !cell.content.is_empty() {
                    work.push((false, cell.content.clone()));
                }
            }
            grids.push((
                entry.id,
                Grid {
                    owner,
                    inline,
                    captions,
                    caption_min: 0.,
                    declared,
                    groups,
                    columns: Vec::new(),
                },
            ));
        }
    }
    grids
}

fn groups<'a>(
    input: &Input<'a>,
    entries: &[Entry<'a>],
    declared: &mut columns::Columns<'a>,
    captions: &mut Vec<Cell<'a>>,
) -> Vec<Group<'a>> {
    use Display::{
        TableCaption, TableColumn, TableColumnGroup, TableFooterGroup, TableHeaderGroup,
        TableRowGroup,
    };
    let group = |e: Entry<'a>| {
        matches!(
            e.role(input),
            Some(
                TableHeaderGroup
                    | TableFooterGroup
                    | TableRowGroup
                    | TableColumn
                    | TableColumnGroup
                    | TableCaption
            )
        )
    };
    let mut header = None;
    let mut footer = None;
    let mut result = Vec::new();
    for run in entries.chunk_by(|a, b| !group(*a) && !group(*b)) {
        let first = run[0];
        if first.role(input) == Some(TableCaption) {
            captions.push(first.cell(input));
        } else if matches!(first.role(input), Some(TableColumn | TableColumnGroup)) {
            declared.push(first, input);
        } else if group(first) {
            let part = Group {
                owner: Some(first.owner(input)),
                rows: rows(input, &first.children(input)),
            };
            match first.role(input) {
                Some(TableHeaderGroup) if header.is_none() => header = Some(part),
                Some(TableFooterGroup) if footer.is_none() => footer = Some(part),
                _ => result.push(part),
            }
        } else {
            result.push(Group {
                owner: None,
                rows: rows(input, run),
            });
        }
    }
    if let Some(first) = header {
        result.insert(0, first);
    }
    result.extend(footer);
    result
}

fn rows<'a>(input: &Input<'a>, entries: &[Entry<'a>]) -> Vec<Row<'a>> {
    let row = |e: Entry<'a>| e.role(input) == Some(Display::TableRow);
    let mut rows = Vec::new();
    for run in entries.chunk_by(|a, b| !row(*a) && !row(*b)) {
        let first = run[0];
        if row(first) {
            rows.push(Row {
                owner: Some(first.owner(input)),
                cells: cells(input, &first.children(input)),
            });
        } else if !run.iter().all(|e| e.space(input)) {
            rows.push(Row {
                owner: None,
                cells: cells(input, run),
            });
        }
    }
    rows
}

fn cells<'a>(input: &Input<'a>, entries: &[Entry<'a>]) -> Vec<Cell<'a>> {
    let cell = |e: Entry<'a>| e.role(input) == Some(Display::TableCell);
    let mut cells = Vec::new();
    for run in entries.chunk_by(|a, b| !cell(*a) && !cell(*b)) {
        let first = run[0];
        if cell(first) {
            cells.push(first.cell(input));
        } else if !run.iter().all(|e| e.space(input)) {
            cells.push(Cell {
                owner: None,
                parent: first.inherited,
                content: run.to_vec(),
            });
        }
    }
    cells
}
