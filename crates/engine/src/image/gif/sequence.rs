//! Native offline GIF sampling. Parse the complete block structure first
//! so a late descriptor cannot exceed the budget after expansion begins.

mod plan;

use super::{Frame, Image, Limit, Result, Screen};
use crate::image::MAX_ENCODED;

#[derive(Debug, Clone, Copy)]
pub enum GifSelection {
    /// A zero-based index within one pass.
    Index(usize),
    /// Elapsed time since the beginning of the first pass.
    Centiseconds(u64),
}

/// Select a single screen from an offline GIF fixture, before disposal.
/// An absent index yields None. Even an unselected corrupt frame fails
/// the request. The document store and interpreted renderer never sample.
pub fn gif_frame(bytes: &[u8], selection: GifSelection) -> Result<Option<Image>> {
    if bytes.len() > MAX_ENCODED {
        return Err(Limit("encoded bytes"));
    }
    let sequence = plan::read(bytes)?;
    let target = sequence.target(selection);
    if target >= sequence.steps.len() {
        // An absent index needs validation but no output allocation.
        for step in sequence.steps {
            step.frame.expand(sequence.screen.width, |_, _| {})?;
        }
        return Ok(None);
    }
    let mut image = sequence.screen.blank()?;
    for (index, step) in sequence.steps.iter().enumerate() {
        let frame = &step.frame;
        if index == target || (index < target && step.disposal <= 1) {
            frame.paint(&mut image)?;
        } else {
            // The selected screen is known in advance. Validate and discard
            // a restore-previous frame instead of backing up a second canvas.
            // Later frames also validate without altering the result.
            frame.expand(image.width, |_, _| {})?;
            if index < target && step.disposal == 2 {
                let color = if frame.transparent.is_some() {
                    [0; 4]
                } else {
                    sequence.background
                };
                clear(&mut image, frame, color);
            }
        }
    }
    Ok(Some(image))
}

fn clear(image: &mut Image, frame: &Frame<'_>, color: [u8; 4]) {
    // Disposal covers the descriptor, including every transparent source pixel.
    let pixels = image.rgba.as_chunks_mut::<4>().0;
    for row in frame.top..frame.top + frame.rows {
        let start = (row * image.width + frame.left) as usize;
        pixels[start..start + frame.columns as usize].fill(color);
    }
}

struct Step<'a> {
    frame: Frame<'a>,
    disposal: u8,
    until: u64,
}

struct Sequence<'a> {
    screen: Screen<'a>,
    background: [u8; 4],
    steps: Vec<Step<'a>>,
    repeats: Option<u16>,
}

impl Sequence<'_> {
    fn target(&self, selection: GifSelection) -> usize {
        let elapsed = match selection {
            GifSelection::Index(index) => return index,
            GifSelection::Centiseconds(time) => time,
        };
        // A valid plan has at least one positive delay. Division avoids
        // multiplying by a loop count or replaying elapsed iterations.
        let last = self.steps.len() - 1;
        let period = self.steps[last].until;
        let finished = match self.repeats {
            None => elapsed >= period,
            Some(0) => false,
            Some(extra) => elapsed / period > u64::from(extra),
        };
        if finished {
            return last;
        }
        let tick = elapsed % period;
        self.steps.partition_point(|step| step.until <= tick)
    }
}
