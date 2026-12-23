use super::*;

#[derive(Default)]
pub(in crate::styled) struct Continuation<'a> {
    opening: Vec<InlineBox<'a>>,
    active: Vec<Fragment<'a>>,
}

impl<'a> Lines<'a> {
    pub(in crate::styled) fn finish_block(
        &mut self,
        flow: &mut Flow<'_>,
        next: Continuation<'a>,
    ) -> Continuation<'a> {
        // INVARIANT: Only pending and painted inline edges can straddle a
        // block. Finish all content under the old block before switching.
        self.finish(flow, None);
        // A block-first item keeps its marker at the content top.
        self.marker = None;
        for buffer in [&mut self.word, &mut self.line] {
            debug_assert!(buffer.is_empty());
            // Short blocks can share scratch storage. Release larger buffers
            // so one complex line cannot pin its capacity for the whole page.
            if buffer.capacity() > 8 {
                *buffer = Vec::new();
            }
        }
        Continuation {
            opening: std::mem::replace(&mut self.opening, next.opening),
            active: std::mem::replace(&mut self.active, next.active),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuse_small_buffers_and_release_large_ones_at_block_boundaries() {
        // Reserve without adding content so each boundary tests retention
        // independently of growth policy during a line break.
        let mut flow = Flow {
            block: Block::viewport(320.),
            scene: Scene::default(),
            floats: None,
            atomic: Default::default(),
            measure: &|_, _| 10.,
        };
        for capacity in [7, 8, 9] {
            let mut lines = Lines {
                word: Vec::with_capacity(capacity),
                line: Vec::with_capacity(capacity),
                ..Lines::default()
            };
            lines.finish_block(&mut flow, Default::default());
            let expected = if capacity <= 8 { capacity } else { 0 };
            assert_eq!(lines.word.capacity(), expected);
            assert_eq!(lines.line.capacity(), expected);
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn alignment_state_fits_the_existing_suspended_flow() {
        // Each open atomic inline retains its parent's line buffers. Enforce
        // the ADR 185 host size before adding any per-line storage.
        let bytes = size_of::<atomic::Suspended>();
        assert!(bytes <= 712, "suspended alignment uses {bytes} bytes");
    }
}
