use engine::image::{Expansion, Images, MAX_DOCUMENT_PIXELS};

// ADR 068 uses the fixed PNG workload as a conservative scale, leaving
// room for the rest of the fixture. This estimate cannot replace fuel.
const WORK: usize = 256 * 1024;
#[cfg(target_arch = "wasm32")]
/// Roughly a third of the fuel of one pass, at the cost of a filtered byte.
const PAGE_WORK: usize = 96 << 20;

pub(in crate::render) struct Admission {
    pixels: usize,
    work: usize,
}

impl Default for Admission {
    fn default() -> Self {
        Self {
            pixels: MAX_DOCUMENT_PIXELS,
            work: WORK,
        }
    }
}

impl Admission {
    #[cfg(target_arch = "wasm32")]
    /// A public page has far more pictures than a fixture and its own fuel.
    pub(in crate::render) fn page() -> Self {
        Self {
            work: PAGE_WORK,
            ..Self::default()
        }
    }

    pub(in crate::render) fn decode(&mut self, images: &mut Images, bytes: &[u8]) -> Option<usize> {
        self.charge(bytes, |admit| images.decode_if(bytes, admit).ok())
    }

    #[cfg(target_arch = "wasm32")]
    /// The same for a picture whose place is already held.
    pub(in crate::render) fn fulfill(&mut self, images: &mut Images, index: usize, bytes: &[u8]) {
        self.charge(bytes, |admit| images.fulfill(index, bytes, admit).ok());
    }

    fn charge<T>(
        &mut self,
        bytes: &[u8],
        decode: impl FnOnce(&mut dyn FnMut(usize, Expansion) -> bool) -> Option<T>,
    ) -> Option<T> {
        // Reject a stream that cannot fit even before parsing its header.
        let available = self.work.checked_sub(bytes.len())?;
        decode(&mut |pixels, expansion| {
            let cost = match expansion {
                Expansion::PngFilteredBytes(n) | Expansion::GifIndices(n) => n,
                // A textured block may require two full transform passes.
                // Count four units per padded sample even for flat blocks.
                Expansion::JpegBlocks(n) => n.saturating_mul(4 * 64),
                // Prediction, transform and color cost about as much.
                Expansion::WebpPixels(n) => n.saturating_mul(8),
            };
            if pixels > self.pixels || cost > available {
                return false;
            }
            // INVARIANT: Debit both counters together before expansion.
            // A bad trailer cannot refund work already performed.
            self.pixels -= pixels;
            self.work = available - cost;
            true
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = include_bytes!("../../../../../tests/fixtures/pattern.png");
    const GIF: &[u8] = include_bytes!("../../../../../tests/fixtures/pattern.gif");
    const JPEG: &[u8] = include_bytes!("../../../../../tests/fixtures/pattern.jpg");

    #[test]
    fn work_charges_include_filters_indices_and_padded_color_blocks() {
        // Seed the remaining budget to put the fixed external fixtures one
        // unit on either side of the cutoff without synthesizing new streams.
        for (bytes, units) in [
            (PNG, (120 * 3 + 1) * 60),
            (GIF, 4 * 3),
            (JPEG, 12 * 8 * 3 * 256),
        ] {
            let cost = bytes.len() + units;
            let mut images = Images::default();
            let mut budget = Admission::default();
            for work in [bytes.len() - 1, cost - 1, cost, cost + 1] {
                budget.work = work;
                let before = budget.pixels;
                let index = budget.decode(&mut images, bytes);
                if work < cost {
                    assert_eq!(index, None);
                    assert_eq!((budget.work, budget.pixels), (work, before));
                } else {
                    let stored = images.get(index.unwrap()).unwrap();
                    assert_eq!(budget.pixels, before - stored.rgba.len() / 4);
                    assert_eq!(budget.work, work - cost);
                }
            }
        }
    }

    #[test]
    fn rejected_headers_and_failed_expansions_have_different_costs() {
        let mut images = Images::default();
        let mut budget = Admission::default();
        assert_eq!(budget.decode(&mut images, b"GIF89a"), None);
        assert_eq!((budget.pixels, budget.work), (MAX_DOCUMENT_PIXELS, WORK));

        // A bad trailer spends the same expansion allowance as success,
        // even though the store publishes neither a slot nor pixels.
        let bad = &GIF[..GIF.len() - 1];
        assert_eq!(budget.decode(&mut images, bad), None);
        assert_eq!(budget.pixels, MAX_DOCUMENT_PIXELS - 12);
        assert_eq!(budget.work, WORK - bad.len() - 12);
        assert_eq!(budget.decode(&mut images, GIF), Some(0));
    }

    #[test]
    fn cumulative_pixels_count_the_entire_screen_even_after_failure() {
        // A one-pixel rectangle at the origin of a 3x2 logical screen.
        let sparse =
            b"GIF89a\x03\0\x02\0\x80\0\0\xff\0\0\0\0\0,\0\0\0\0\x01\0\x01\0\0\x02\x02\x44\x01\0;";
        let mut images = Images::default();
        for remaining in [5, 6, 7] {
            let mut budget = Admission {
                pixels: remaining + 6,
                ..Admission::default()
            };
            assert_eq!(
                budget.decode(&mut images, &sparse[..sparse.len() - 1]),
                None
            );
            let after_failure = budget.work;
            assert_eq!(budget.pixels, remaining);
            assert_eq!(budget.decode(&mut images, sparse).is_some(), remaining >= 6);
            if remaining < 6 {
                assert_eq!((budget.pixels, budget.work), (remaining, after_failure));
            } else {
                assert_eq!(budget.pixels, remaining - 6);
                assert_eq!(budget.work, after_failure - sparse.len() - 1);
            }
        }
    }
}
