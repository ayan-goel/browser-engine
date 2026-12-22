use super::*;
use crate::wire::{message, vector};

fn ticket(lifetime: u32, value: &[u8], extensions: &[u8]) -> Vec<u8> {
    let mut body = lifetime.to_be_bytes().to_vec();
    body.extend([0; 5]); // Synthetic age adjustment and empty nonce.
    body.extend(vector(value).unwrap());
    body.extend(vector(extensions).unwrap());
    message(4, &body).unwrap()
}

#[test]
fn arbitrary_fragments_and_coalesced_messages() {
    let bytes = ticket(0, &[1], &[]).repeat(2);
    for split in 1..bytes.len() {
        let mut tickets = Tickets::default();
        tickets.push(&bytes[..split]).unwrap();
        assert_eq!(tickets.incomplete(), split != bytes.len() / 2);
        tickets.push(&bytes[split..]).unwrap();
        assert!(!tickets.incomplete());
        assert_eq!(tickets.count, 2);
    }
    let mut tickets = Tickets::default();
    for byte in bytes.chunks(1) {
        tickets.push(byte).unwrap();
    }
    assert_eq!(tickets.count, 2);
}

#[test]
fn lengths_and_lifetimes_have_independent_limits() {
    for size in [16383, 16384, 16385] {
        let bytes = ticket(1, &vec![0; size - 17], &[]);
        assert_eq!(bytes.len(), size);
        let mut tickets = Tickets::default();
        let result = tickets.push(&bytes[..4]);
        if size > 16384 {
            assert_eq!(result, Err(Error::Limit));
        } else {
            result.unwrap();
            tickets.push(&bytes[4..]).unwrap();
            assert!(!tickets.incomplete());
        }
    }
    for lifetime in [604799, 604800, 604801] {
        let bytes = ticket(lifetime, &[1], &[]);
        assert_eq!(Tickets::default().push(&bytes).is_ok(), lifetime <= 604800);
    }
}

#[test]
fn extensions_are_bounded_unique_and_context_specific() {
    let early = [0, 42, 0, 4, 0, 0, 0, 1];
    for count in [15u8, 16, 17] {
        let mut extensions = early.to_vec();
        for id in 1..count {
            extensions.extend([255, id, 0, 0]);
        }
        let result = Tickets::default().push(&ticket(1, &[1], &extensions));
        assert_eq!(result.is_ok(), count <= 16);
    }
    for extensions in [
        early.repeat(2),
        vec![0, 42, 0, 1, 0],
        vec![0, 16, 0, 0],
        [255, 1, 0, 0].repeat(2),
        vec![255, 1, 0, 1],
        vec![255],
    ] {
        assert!(
            Tickets::default()
                .push(&ticket(1, &[1], &extensions))
                .is_err()
        );
    }
}

#[test]
fn invalid_fields_and_wrong_message_types_fail() {
    let valid = ticket(1, &[1], &[]);
    for index in [12, 14, 17] {
        let mut broken = valid.clone();
        broken[index] = 255;
        assert_eq!(Tickets::default().push(&broken), Err(Error::Length));
    }
    let mut trailing = valid;
    trailing.push(0);
    trailing[3] += 1;
    for bytes in [vec![], vec![24], ticket(1, &[], &[]), trailing] {
        assert!(Tickets::default().push(&bytes).is_err());
    }
}
