//! Pictures at another size. Each pixel averages everything it covers when
//! shrinking and mixes its neighbors when growing.

/// Source pixels averaged along one axis for one result.
const MAX_REACH: usize = 8;

pub(super) struct Scaled<'a> {
    pixels: &'a [[u8; 4]],
    size: (usize, usize),
    /// Source pixels per device pixel.
    step: (f64, f64),
}

impl<'a> Scaled<'a> {
    pub fn new(pixels: &'a [[u8; 4]], size: (usize, usize), shown: (f64, f64)) -> Self {
        Self {
            pixels,
            size,
            step: (size.0 as f64 / shown.0, size.1 as f64 / shown.1),
        }
    }

    /// The color at a point measured from the corner of the shown picture.
    pub fn at(&self, x: f64, y: f64) -> [u8; 4] {
        let (u, v) = (x * self.step.0, y * self.step.1);
        let (across, columns) = taps(u, self.step.0, self.size.0);
        let (down, rows) = taps(v, self.step.1, self.size.1);
        if columns == 1 && rows == 1 {
            return self.pixels[down[0].0 * self.size.0 + across[0].0];
        }
        // Opacity weighs each color, or hidden pixels would show at edges.
        let mut sum = [0_u32; 4];
        for &(j, tall) in &down[..rows] {
            let line = &self.pixels[j * self.size.0..][..self.size.0];
            for &(i, wide) in &across[..columns] {
                let [r, g, b, a] = line[i];
                let weight = tall * wide * u32::from(a);
                sum[0] += u32::from(r) * weight;
                sum[1] += u32::from(g) * weight;
                sum[2] += u32::from(b) * weight;
                sum[3] += weight;
            }
        }
        let weight = sum[3];
        if weight == 0 {
            return [0; 4];
        }
        let channel = |i: usize| ((sum[i] + weight / 2) / weight) as u8;
        // Weights along each axis add up to 128.
        let alpha = (weight + (1 << 13)) >> 14;
        [channel(0), channel(1), channel(2), alpha as u8]
    }
}

type Taps = [(usize, u32); MAX_REACH];

/// The pixels that count along one axis and their weights, 128 in total.
fn taps(at: f64, step: f64, size: usize) -> (Taps, usize) {
    let mut out = [(0, 128); MAX_REACH];
    let last = size - 1;
    if (step - 1.).abs() < 1e-3 {
        out[0].0 = (at as usize).min(last);
        return (out, 1);
    }
    if step < 1. {
        // Between the centers of two pixels.
        let center = (at - 0.5).max(0.);
        let low = (center as usize).min(last);
        let share = ((center - low as f64) * 128.).round().clamp(0., 128.) as u32;
        if share == 0 || low == last {
            out[0].0 = low;
            return (out, 1);
        }
        if share == 128 {
            out[0].0 = low + 1;
            return (out, 1);
        }
        out[0] = (low, 128 - share);
        out[1] = (low + 1, share);
        return (out, 2);
    }
    let start = (at - step / 2.).max(0.);
    let first = (start as usize).min(last);
    let end = (at + step / 2.).min(size as f64);
    let count = (end.ceil() as usize).saturating_sub(first).max(1);
    let used = count.min(MAX_REACH);
    let mut left = 128;
    for (n, tap) in out[..used].iter_mut().enumerate() {
        // Far smaller pictures take samples spread over the whole reach.
        tap.0 = (first + n * count / used).min(last);
        tap.1 = (left as f64 / (used - n) as f64).round() as u32;
        if count == used {
            let from = (first + n) as f64;
            let part = (end.min(from + 1.) - start.max(from)) / (end - start);
            tap.1 = ((part * 128.).round() as u32).min(left);
        }
        if n + 1 == used {
            tap.1 = left;
        }
        left -= tap.1;
    }
    (out, used)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_always_add_up_and_stay_inside_the_picture() {
        for size in [1, 2, 7, 100] {
            for shown in [1., 3., 7.5, 99., 100., 101., 640.] {
                let step = size as f64 / shown;
                for x in 0..shown as usize {
                    let (taps, count) = taps((x as f64 + 0.5) * step, step, size);
                    let sum: u32 = taps[..count].iter().map(|t| t.1).sum();
                    assert_eq!(sum, 128, "{size} {shown} {x}");
                    assert!(taps[..count].iter().all(|t| t.0 < size));
                }
            }
        }
    }

    #[test]
    fn shrinking_averages_and_growing_mixes_without_hidden_colors() {
        let checks: Vec<[u8; 4]> = (0..16)
            .map(|i| {
                if (i % 4 + i / 4) % 2 == 0 {
                    [0, 0, 0, 255]
                } else {
                    [255; 4]
                }
            })
            .collect();
        let half = Scaled::new(&checks, (4, 4), (2., 2.));
        assert_eq!(half.at(0.5, 0.5), [128, 128, 128, 255]);
        let pair = [[255, 0, 0, 255], [0, 255, 0, 0]];
        let wide = Scaled::new(&pair, (2, 1), (4., 1.));
        assert_eq!(wide.at(0.5, 0.5), [255, 0, 0, 255]);
        assert_eq!(wide.at(1.5, 0.5), [255, 0, 0, 191]);
        assert_eq!(wide.at(3.5, 0.5)[3], 0);
        let same = Scaled::new(&checks, (4, 4), (4., 4.));
        assert_eq!(same.at(1.5, 0.5), [255; 4]);
    }
}
