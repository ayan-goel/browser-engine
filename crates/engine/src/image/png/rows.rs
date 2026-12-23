use super::{Format, Limit, Malformed, Result, inflate};

pub(super) fn decode(
    compressed: &[u8],
    format: Format<'_>,
    width: usize,
    size: usize,
    filtered: usize,
) -> Result<Vec<u8>> {
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(size)
        .map_err(|_| Limit("allocation"))?;

    // The validated dimensions bound both rows and the exact output count.
    // Filters need the previous unfiltered row, independent of DEFLATE history.
    let stride = format.row_bytes(width);
    let mut previous = vec![0; stride];
    let mut row = Vec::with_capacity(stride);
    let mut filter = None;
    inflate::decode(compressed, filtered, |byte| {
        let Some(kind) = filter else {
            if byte > 4 {
                return Err(Malformed);
            }
            filter = Some(byte);
            return Ok(());
        };
        let index = row.len();
        // The only packed formats have one channel. Their predictors use
        // the preceding byte, including any padding in the previous row.
        let left = index.checked_sub(format.channels);
        let a = left.map_or(0, |i| row[i]);
        let b = previous[index];
        let c = left.map_or(0, |i| previous[i]);
        let predictor = match kind {
            0 => 0,
            1 => a,
            2 => b,
            3 => u8::midpoint(a, b),
            _ => paeth(a, b, c),
        };
        row.push(byte.wrapping_add(predictor));
        if row.len() == stride {
            format.expand_row(&row, width, &mut rgba)?;
            std::mem::swap(&mut previous, &mut row);
            row.clear();
            filter = None;
        }
        Ok(())
    })?;
    Ok(rgba)
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    // PNG specifies the tie order left, up, then upper left. Compare
    // distances in signed arithmetic before reducing the final sample.
    let p = i16::from(a) + i16::from(b) - i16::from(c);
    let [da, db, dc] = [a, b, c].map(|value| p.abs_diff(i16::from(value)));
    if da <= db && da <= dc {
        a
    } else if db <= dc {
        b
    } else {
        c
    }
}

impl Format<'_> {
    fn expand_row(&self, row: &[u8], width: usize, rgba: &mut Vec<u8>) -> Result<()> {
        if self.depth == 8 {
            for pixel in row.chunks_exact(self.channels) {
                rgba.extend_from_slice(&self.expand(pixel)?);
            }
        } else {
            // Samples are MSB first. Stop at the declared width so padding
            // can never consume an output pixel or trigger a palette lookup.
            let depth = usize::from(self.depth);
            for x in 0..width {
                let bit = x * depth;
                let value = (row[bit / 8] >> (8 - depth - bit % 8)) & self.sample_max();
                rgba.extend_from_slice(&self.expand(&[value])?);
            }
        }
        Ok(())
    }

    fn expand(&self, sample: &[u8]) -> Result<[u8; 4]> {
        let alpha = |key: &[u8]| if key == self.transparency { 0 } else { 255 };
        match *sample {
            [index] if self.color == 3 => {
                let index = usize::from(index);
                let (palette, _) = self.palette.as_chunks::<3>();
                let &[r, g, b] = palette.get(index).ok_or(Malformed)?;
                let a = self.transparency.get(index).copied().unwrap_or(255);
                Ok([r, g, b, a])
            }
            [v] => {
                // Match tRNS in the source range before scaling to RGBA8.
                let gray = v * (255 / self.sample_max());
                Ok([gray, gray, gray, alpha(&[0, v])])
            }
            [v, a] => Ok([v, v, v, a]),
            [r, g, b] => Ok([r, g, b, alpha(&[0, r, 0, g, 0, b])]),
            [r, g, b, a] => Ok([r, g, b, a]),
            _ => Err(Malformed),
        }
    }
}
