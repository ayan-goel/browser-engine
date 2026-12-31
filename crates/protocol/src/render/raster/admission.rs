use engine::image::{Expansion, Images, MAX_DOCUMENT_PIXELS};

// ADR 068 uses the fixed PNG workload as a conservative scale, leaving
// room for the rest of the fixture. This estimate cannot replace fuel.
const WORK: u64 = 256 * 1024;
#[cfg(any(test, target_arch = "wasm32"))]
/// What one pass can spend on a page and its pictures together, a little
/// below its fuel.
const PAGE_WORK: u64 = 5_600_000_000;
#[cfg(any(test, target_arch = "wasm32"))]
/// Fuel for parsing, styling and placing one byte of markup, measured on
/// long articles and news pages.
const MARKUP: u64 = 2_600;

pub(in crate::render) struct Admission {
    pixels: usize,
    work: u64,
    cost: fn(usize, &Expansion) -> u64,
}

impl Default for Admission {
    fn default() -> Self {
        Self {
            pixels: MAX_DOCUMENT_PIXELS,
            work: WORK,
            cost: units,
        }
    }
}

impl Admission {
    #[cfg(any(test, target_arch = "wasm32"))]
    /// A public page has far more pictures than a fixture and its own fuel.
    ///
    /// Heavy markup leaves less for pictures. Without that, a long page used
    /// its fuel up while decoding and showed nothing.
    pub(in crate::render) fn page(markup: usize) -> Self {
        let page = markup as u64 * MARKUP;
        Self {
            work: PAGE_WORK
                .saturating_sub(page)
                .clamp(1_000_000_000, 3_500_000_000),
            cost: fuel,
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
        let least = bytes.len() as u64;
        let available = self.work.checked_sub(least).map(|_| self.work)?;
        decode(&mut |pixels, expansion| {
            let cost = (self.cost)(bytes.len(), &expansion);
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

/// One unit is a filtered or compressed byte of the fixture workload.
fn units(bytes: usize, expansion: &Expansion) -> u64 {
    let expanded = match *expansion {
        Expansion::PngFilteredBytes(n) | Expansion::GifIndices(n) => n as u64,
        // A textured block may require two full transform passes.
        // Count four units per padded sample even for flat blocks.
        Expansion::JpegBlocks(n) => n as u64 * (4 * 64),
        // Prediction, transform and color cost about as much.
        Expansion::WebpPixels(n) => n as u64 * 8,
    };
    bytes as u64 + expanded
}

/// Fuel that decoding takes in the guest, measured on photos of several
/// sizes and qualities and rounded up. Estimates that were too low let one
/// picture use up the page's fuel, and then nothing at all was drawn.
#[cfg(any(test, target_arch = "wasm32"))]
fn fuel(bytes: usize, expansion: &Expansion) -> u64 {
    let (count, each, byte) = match *expansion {
        Expansion::PngFilteredBytes(n) => (n, 400, 700),
        Expansion::GifIndices(n) => (n, 400, 700),
        Expansion::JpegBlocks(n) => (n, 26_000, 1_400),
        Expansion::WebpPixels(n) => (n, 780, 2_700),
    };
    count as u64 * each + bytes as u64 * byte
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
            let cost = (bytes.len() + units) as u64;
            let least = bytes.len() as u64;
            let mut images = Images::default();
            let mut budget = Admission::default();
            for work in [least - 1, cost - 1, cost, cost + 1] {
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
        assert_eq!(budget.work, WORK - bad.len() as u64 - 12);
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
                assert_eq!(budget.work, after_failure - sparse.len() as u64 - 1);
            }
        }
    }

    #[test]
    fn a_page_pays_for_its_markup_before_its_pictures() {
        // A photo of 1.8 million pixels, as one page delivered it.
        let photo = fuel(638_250, &Expansion::WebpPixels(1346 * 1360));
        assert!((2_900_000_000..3_400_000_000).contains(&photo));
        assert!(Admission::page(20_000).work > photo);
        assert!(Admission::page(1_800_000).work < photo);
        // Even the longest page can still show a few small pictures.
        let small = fuel(8_000, &Expansion::WebpPixels(252 * 252));
        assert!(Admission::page(2 << 20).work > 10 * small);
    }
}
