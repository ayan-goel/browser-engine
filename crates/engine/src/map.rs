//! Hash tables for keys that the page itself controls.
use std::hash::{BuildHasherDefault, Hasher};

/// A multiplicative hash. Fuel already bounds what a hostile page can spend
/// on collisions, and the default hash costs far more in the guest, where
/// it took an eighth of all work.
#[derive(Default)]
pub struct Fast(u64);

impl Fast {
    fn mix(&mut self, n: u64) {
        self.0 = (self.0 ^ n).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}

impl Hasher for Fast {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.mix(u64::from_le_bytes(*word));
            // Carry the high bits down before the next word meets them.
            self.0 ^= self.0 >> 32;
        }
        for &b in rest {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }

    fn write_u32(&mut self, n: u32) {
        self.mix(n.into());
    }

    fn write_u64(&mut self, n: u64) {
        self.mix(n);
    }

    fn write_usize(&mut self, n: usize) {
        self.mix(n as u64);
    }

    fn finish(&self) -> u64 {
        // The table reads the low bits for a bucket and the high for a tag.
        self.0 ^ (self.0 >> 29)
    }
}

pub type HashMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<Fast>>;
pub type HashSet<K> = std::collections::HashSet<K, BuildHasherDefault<Fast>>;
