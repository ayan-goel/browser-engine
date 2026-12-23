//! SOF2 keeps quantized blocks in interleaved order until the final scan.

mod ac;
mod plan;

use super::entropy::Huffman;
use super::header::{Frame, Tables};
use super::{Bits, Expansion, Image, Limit, Malformed, Result, Unsupported, rgba_len, transform};
use std::ops::RangeInclusive;

type Block = [i16; 64];

struct Scan<'a> {
    data: &'a [u8],
    pass: Pass<'a>,
    low: u8,
    refine: bool,
}

enum Pass<'a> {
    Dc([Option<Huffman<'a>>; 3]),
    Ac {
        plane: Plane,
        band: RangeInclusive<usize>,
        table: Huffman<'a>,
    },
}

pub(super) fn decode(
    frame: Frame<'_>,
    tables: Tables<'_>,
    data: &[u8],
    remaining: usize,
    check: impl FnOnce(usize, Expansion) -> Result<()>,
) -> Result<Image> {
    if frame.interval != 0 {
        return Err(Unsupported);
    }
    let size = rgba_len(frame.width, frame.height, remaining)?;
    let count = frame.blocks();
    // INVARIANT: Cap scratch at 16 MiB and account for its overlap
    // with the pending output before allocating either buffer.
    if count > 131_072 {
        return Err(Limit("JPEG blocks"));
    }
    let plan = plan::parse(&frame, tables, data)?;
    if count * size_of::<Block>() > remaining - size {
        return Err(Limit("document bytes"));
    }
    check(size, Expansion::JpegBlocks(count + plan.visits))?;
    let mut blocks = Vec::new();
    blocks
        .try_reserve_exact(count)
        .map_err(|_| Limit("allocation"))?;
    blocks.resize(count, [0; 64]);
    for scan in plan.scans.into_iter().flatten() {
        scan.apply(&frame, &mut blocks)?;
    }

    let mut coefficients = blocks.iter();
    frame.render(size, |channel, _| {
        let block = coefficients.next().ok_or(Malformed)?;
        let quant = frame.quant[channel];
        Ok(transform::inverse(std::array::from_fn(|i| {
            i32::from(block[i]) * i32::from(quant[i])
        })))
    })
}

impl Scan<'_> {
    fn apply(self, frame: &Frame<'_>, blocks: &mut [Block]) -> Result<()> {
        let mut bits = Bits::new(self.data);
        match self.pass {
            Pass::Dc(tables) => {
                let mut predictors = [0; 3];
                let luma = frame.horizontal * frame.vertical;
                for unit in blocks.chunks_exact_mut(frame.unit_len()) {
                    for (position, block) in unit.iter_mut().enumerate() {
                        let channel = (position + 1).saturating_sub(luma);
                        if self.refine {
                            // DC refinement appends a two's-complement bit,
                            // even for negative predictors. AC uses magnitude.
                            block[0] |= (bits.bit()? as i16) << self.low;
                        } else {
                            let size = tables[channel].ok_or(Malformed)?.symbol(&mut bits)?;
                            predictors[channel] += bits.amplitude(size)?;
                            let dc = predictors[channel] << self.low;
                            if !(-1024..=1023).contains(&dc) {
                                return Err(Malformed);
                            }
                            block[0] = dc as i16;
                        }
                    }
                }
            }
            Pass::Ac { plane, band, table } => {
                let mut run = 0;
                for y in 0..plane.rows {
                    for x in 0..plane.columns {
                        let block = &mut blocks[plane.index(frame, x, y)];
                        ac::decode(
                            &mut bits,
                            table,
                            &mut block[band.clone()],
                            self.low,
                            self.refine,
                            &mut run,
                        )?;
                    }
                }
                if run != 0 {
                    return Err(Malformed);
                }
            }
        }
        bits.end_of_scan()
    }
}

struct Plane {
    channel: usize,
    columns: usize,
    rows: usize,
}

impl Plane {
    fn new(frame: &Frame<'_>, channel: usize) -> Self {
        if channel == 0 {
            Self {
                channel,
                columns: (frame.width as usize).div_ceil(8),
                rows: (frame.height as usize).div_ceil(8),
            }
        } else {
            Self {
                channel,
                columns: frame.columns(),
                rows: (frame.height as usize).div_ceil(8 * frame.vertical),
            }
        }
    }

    fn index(&self, frame: &Frame<'_>, x: usize, y: usize) -> usize {
        // AC scans traverse the visible block grid, skipping dummy luma
        // blocks at right and bottom. DC and output use padded units.
        let len = frame.unit_len();
        if self.channel != 0 {
            return (y * frame.columns() + x) * len + len - 3 + self.channel;
        }
        let (h, v) = (frame.horizontal, frame.vertical);
        let unit = y / v * frame.columns() + x / h;
        unit * len + y % v * h + x % h
    }
}
