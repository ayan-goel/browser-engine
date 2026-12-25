//! Hand-built structures for shapes that no real certificate should have.
use super::*;
use der::*;

const RECEIPTS: &[u8] = &[0x2b, 6, 1, 4, 1, 0xd6, 0x79, 2, 4, 2];
const POISON: &[u8] = &[0x2b, 6, 1, 4, 1, 0xd6, 0x79, 2, 4, 3];

fn vector(bytes: &[u8]) -> Vec<u8> {
    crate::wire::vector(bytes).unwrap()
}

fn entry(version: u8) -> Vec<u8> {
    let mut entry = vec![version];
    entry.extend([7; 32]);
    entry.extend(9_u64.to_be_bytes());
    entry.extend([0, 0, 4, 3]);
    entry.extend(vector(&[1, 2]));
    entry
}

fn list(entries: &[Vec<u8>]) -> Vec<u8> {
    vector(
        &entries
            .iter()
            .flat_map(|entry| vector(entry))
            .collect::<Vec<_>>(),
    )
}

fn parsed(bytes: &[u8]) -> Result<usize, Failure> {
    receipts::parse(bytes).map(|receipts| receipts.len())
}

#[test]
fn lists_need_exact_lengths_and_a_bounded_count() {
    let good = list(&[entry(0), entry(0)]);
    assert_eq!(parsed(&good), Ok(2));
    for end in 0..good.len() {
        assert_eq!(parsed(&good[..end]), Err(Failure::List));
    }
    assert_eq!(parsed(&[&good[..], &[0]].concat()), Err(Failure::List));
    // Empty list, empty entry, trailing entry data and an empty signature.
    let mut long = entry(0);
    long.push(0);
    let mut unsigned = entry(0);
    unsigned.truncate(unsigned.len() - 3);
    unsigned.push(0);
    for bad in [vec![], vec![vec![]], vec![long], vec![unsigned]] {
        assert_eq!(parsed(&list(&bad)), Err(Failure::List));
    }
    // Unsupported versions earn nothing but still use up the bound.
    assert_eq!(parsed(&list(&[entry(1), entry(0), vec![255]])), Ok(1));
    let max = receipts::MAX_RECEIPTS;
    assert_eq!(parsed(&list(&vec![entry(0); max])), Ok(max));
    for version in [0, 1] {
        assert_eq!(
            parsed(&list(&vec![entry(version); max + 1])),
            Err(Failure::List)
        );
    }
}

fn extension(oid: &[u8], middle: &[u8], value: &[u8]) -> Vec<u8> {
    let oid = wrap(OID, &[oid]).unwrap();
    let value = wrap(OCTETS, &[value]).unwrap();
    wrap(SEQUENCE, &[&oid, middle, &value]).unwrap()
}

/// A leaf with the given extensions and otherwise minimal accepted fields.
fn leaf(version: u8, extensions: &[Vec<u8>]) -> Vec<u8> {
    let empty = [SEQUENCE, 0];
    let time = [&[0x17, 13][..], b"270101000000Z"].concat();
    let dates = wrap(SEQUENCE, &[&time, &time]).unwrap();
    let inner = wrap(SEQUENCE, &[&extensions.concat()]).unwrap();
    let fields: [&[u8]; 9] = [
        &[0xa0, 3, INTEGER, 1, version],
        &[INTEGER, 1, 5],
        &empty,
        &empty,
        &dates,
        &empty,
        &empty,
        // Both obsolete identifiers must survive reconstruction.
        &[0x81, 2, 0, 1, 0x82, 2, 0, 2],
        &wrap(0xa3, &[&inner]).unwrap(),
    ];
    let tbs = wrap(SEQUENCE, &fields).unwrap();
    wrap(SEQUENCE, &[&tbs, &empty, &[BITS, 1, 0]]).unwrap()
}

#[test]
fn only_one_plain_receipt_extension_is_removed() {
    let name = extension(&[0x55, 0x1d, 0x11], &[], &[1]);
    let value = wrap(OCTETS, &[b"list"]).unwrap();
    let good = extension(RECEIPTS, &[], &value);
    let refused = |version, extensions: &[Vec<u8>]| {
        precert::rebuild(&leaf(version, extensions)).err().unwrap()
    };

    // The rebuilt body equals the same leaf encoded without the extension.
    let expected = leaf(2, &[name.clone(), name.clone()]);
    let body = only(&expected, SEQUENCE).unwrap();
    let source = leaf(2, &[name.clone(), good.clone(), name.clone()]);
    let rebuilt = precert::rebuild(&source).unwrap();
    assert!(body.starts_with(&rebuilt.tbs));
    assert_eq!(rebuilt.receipts, b"list");

    assert_eq!(refused(2, std::slice::from_ref(&name)), Failure::Absent);
    assert_eq!(refused(1, &[name.clone(), good.clone()]), Failure::Leaf);
    assert_eq!(refused(2, std::slice::from_ref(&good)), Failure::Leaf);
    assert_eq!(
        refused(2, &[name.clone(), good.clone(), good.clone()]),
        Failure::Leaf
    );
    let poison = extension(POISON, &[1, 1, 255], &[5, 0]);
    assert_eq!(refused(2, &[name.clone(), good, poison]), Failure::Leaf);
    // A criticality flag, a missing inner octet string and trailing data.
    for bad in [
        extension(RECEIPTS, &[1, 1, 255], &value),
        extension(RECEIPTS, &[1, 1, 0], &value),
        extension(RECEIPTS, &[], b"list"),
        extension(RECEIPTS, &[], &[&value[..], &[0]].concat()),
    ] {
        assert_eq!(refused(2, &[name.clone(), bad]), Failure::Leaf);
    }
}

#[test]
fn der_lengths_must_be_minimal_and_two_octets_at_most() {
    for (len, header) in [
        (0x7f, vec![4, 0x7f]),
        (0x80, vec![4, 0x81, 0x80]),
        (0xff, vec![4, 0x81, 0xff]),
        (0x100, vec![4, 0x82, 1, 0]),
        (0xffff, vec![4, 0x82, 0xff, 0xff]),
    ] {
        let body = vec![9; len];
        let encoded = wrap(OCTETS, &[&body]).unwrap();
        assert!(encoded.starts_with(&header));
        assert_eq!(only(&encoded, OCTETS), Some(&body[..]));
        assert_eq!(only(&encoded, INTEGER), None);
    }
    assert_eq!(wrap(OCTETS, &[&[0; 0x8000], &[0; 0x8000]]), None);
    for header in [
        &[0x80][..],
        &[0x81, 1],
        &[0x82, 0, 0x80],
        &[0x83, 0, 0, 1],
        &[0xff],
    ] {
        let bytes = [&[4], header, &[0; 300]].concat();
        assert_eq!(Der(&bytes).optional(OCTETS), None);
    }
}
