//! Changes to every signed or framed byte. None may keep full credit.
use super::*;
use der::*;

/// Where webpki alone is responsible, after the signed certificate body.
fn outer_fields(leaf: &[u8]) -> usize {
    let mut outer = Der(only(leaf, SEQUENCE).unwrap());
    outer.optional(SEQUENCE).unwrap();
    leaf.len() - outer.0.len()
}

#[test]
fn no_changed_byte_of_the_signed_body_keeps_every_receipt() {
    // Two bits per byte reach tags, lengths, dates, names, keys and all
    // receipt fields. The outer signature belongs to the mandatory webpki
    // check, so the loop stops where that begins.
    for (pinned, full) in [(AMAZON, 3), (VECTOR, 2)] {
        let logs = pinned.snapshot();
        let end = outer_fields(pinned.leaf);
        assert!(end > 200);
        let mut leaf = pinned.leaf.to_vec();
        for index in 0..end {
            for bit in [0x01, 0x80] {
                leaf[index] ^= bit;
                let count = pinned.count(&leaf, &logs, pinned.at).unwrap_or(0);
                assert!(count < full, "byte {index} bit {bit:#x} kept {count}");
                leaf[index] ^= bit;
            }
        }
        assert_eq!(pinned.count(&leaf, &logs, pinned.at), Ok(full));
    }
}

#[test]
fn every_truncation_and_any_trailing_byte_is_refused() {
    for pinned in [AMAZON, VECTOR] {
        for end in 0..pinned.leaf.len() {
            assert_eq!(
                precert::rebuild(&pinned.leaf[..end]).err(),
                Some(Failure::Leaf)
            );
        }
        let longer = [pinned.leaf, &[0]].concat();
        assert_eq!(precert::rebuild(&longer).err(), Some(Failure::Leaf));
    }
    let oversized = vec![0x30; usize::from(u16::MAX) + 1];
    assert_eq!(precert::rebuild(&oversized).err(), Some(Failure::Leaf));
}

#[test]
fn each_signed_field_is_bound_for_both_key_types() {
    let precert = precert::rebuild(VECTOR.leaf).unwrap();
    let logs = VECTOR.snapshot();
    let issuer = digest(&SHA256, spki(VECTOR.issuer).as_ref());
    let other = digest(&SHA256, b"another issuer");
    for index in 0..2 {
        let read = || {
            receipts::parse(precert.receipts)
                .unwrap()
                .swap_remove(index)
        };
        let valid = |receipt: &receipts::Receipt<'_>, issuer: &[u8], tbs: &[u8]| {
            let log = &logs.logs()[logs.find(&receipt.log_id).unwrap()];
            let signed = receipt.signed(issuer, tbs);
            log.key.verify(receipt.scheme, &signed, receipt.signature)
        };
        let good = read();
        assert!(valid(&good, issuer.as_ref(), &precert.tbs));
        assert!(!valid(&good, other.as_ref(), &precert.tbs));
        assert!(!valid(&good, issuer.as_ref(), &precert.tbs[1..]));

        let mut changed = read();
        changed.issued_ms += 1;
        assert!(!valid(&changed, issuer.as_ref(), &precert.tbs));
        let mut changed = read();
        changed.extensions = &[0];
        assert!(!valid(&changed, issuer.as_ref(), &precert.tbs));
        let mut changed = read();
        changed.signature = receipts::parse(precert.receipts).unwrap()[1 - index].signature;
        assert!(!valid(&changed, issuer.as_ref(), &precert.tbs));
        // Another hash, the other signature type and anonymous signatures.
        for scheme in [
            [2, good.scheme[1]],
            [4, good.scheme[1] ^ 2],
            [4, 0],
            [5, 3],
            [8, 4],
        ] {
            let mut changed = read();
            changed.scheme = scheme;
            assert!(
                !valid(&changed, issuer.as_ref(), &precert.tbs),
                "{scheme:?}"
            );
        }
    }
}
