use super::{Format, Limit, Malformed, Result, inflate};

pub(super) fn decode(
    compressed: &[u8],
    format: Format<'_>,
    width: usize,
    size: usize,
) -> Result<Vec<u8>> {
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(size)
        .map_err(|_| Limit("allocation"))?;

    // The validated dimensions bound both rows and the exact output count.
    // Filters need the previous unfiltered row, independent of DEFLATE history.
    let stride = width * format.channels;
    let mut previous = vec![0; stride];
    let mut row = Vec::with_capacity(stride);
    let mut filter = None;
    let height = size / 4 / width;
    inflate::decode(compressed, (stride + 1) * height, |byte| {
        let Some(kind) = filter else {
            if byte > 4 {
                return Err(Malformed);
            }
            filter = Some(byte);
            return Ok(());
        };
        let index = row.len();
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
            for pixel in row.chunks_exact(format.channels) {
                rgba.extend_from_slice(&format.expand(pixel)?);
            }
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
            [v] => Ok([v, v, v, alpha(&[0, v])]),
            [v, a] => Ok([v, v, v, a]),
            [r, g, b] => Ok([r, g, b, alpha(&[0, r, 0, g, 0, b])]),
            [r, g, b, a] => Ok([r, g, b, a]),
            _ => Err(Malformed),
        }
    }
}
