use super::*;
use spacing::Strut;

impl<'a> Lines<'a> {
    /// Start a block container with its first formatted line pending.
    pub(in crate::styled) fn container(style: &'a Computed) -> Self {
        Self {
            indents: true,
            ..Self::for_block(style)
        }
    }

    pub(in crate::styled) fn enter(&mut self, style: &'a Computed) {
        self.block_style = Some(style);
        self.indents = true;
        self.count = 0;
    }

    /// Resume the anonymous lines after a child block. They are never the
    /// container's first, except in a grid where each run is its own item.
    pub(in crate::styled) fn leave(&mut self, outer: &'a Computed) {
        self.block_style = Some(outer);
        self.indents = outer.display.is_grid();
    }

    pub(super) fn strut(&self) -> Strut {
        self.block_style.map_or(
            Strut {
                font: Font::default(),
                extra: 0.,
            },
            |style| Strut {
                font: style.font,
                extra: style.letter_spacing() + style.word_spacing(),
            },
        )
    }

    // An ordinary leading span keeps fitting, alignment, floats and paint
    // on one advance. It has no item, so the indentation is never a hit.
    pub(super) fn indent_first(&mut self, flow: &Flow<'_>) {
        let empty = |s: &Span<'_>| matches!(s.part, Part::End) && s.width == 0.;
        if self.word.iter().all(empty) {
            return;
        }
        self.indents = false;
        let Some(indent) = self.block_style.map(Computed::text_indent) else {
            return;
        };
        // Intrinsic contributions treat a percentage as zero because the
        // containing width is still unknown.
        let intrinsic = self.table_probe.is_some() || flow.atomic.probe.is_some();
        let basis = if intrinsic { 0. } else { flow.block.width };
        let width = boxes::px(indent, basis).unwrap_or_default();
        if width != 0. {
            self.word.insert(
                0,
                Span {
                    part: Part::Indent,
                    width,
                },
            );
        }
    }
}
