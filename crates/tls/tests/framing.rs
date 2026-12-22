use tls::{Error, record_len};

fn length(kind: u8, len: u16) -> Result<usize, Error> {
    let [hi, lo] = len.to_be_bytes();
    record_len(&[kind, 3, 3, hi, lo])
}

#[test]
fn header_bounds_precede_payload_buffering() {
    for (kind, min, max) in [(20, 1, 1), (22, 1, 16384), (23, 17, 16401)] {
        assert_eq!(length(kind, min - 1), Err(Error::Length));
        assert_eq!(length(kind, min), Ok(5 + usize::from(min)));
        assert_eq!(length(kind, max), Ok(5 + usize::from(max)));
        assert_eq!(length(kind, max + 1), Err(Error::Length));
        if max > min {
            assert_eq!(length(kind, max - 1), Ok(4 + usize::from(max)));
        }
    }
}

#[test]
fn short_unknown_and_plain_alert_records_fail() {
    for n in 0..5 {
        assert_eq!(record_len(&[22, 3, 3, 0, 1][..n]), Err(Error::Length));
    }
    assert_eq!(length(21, 2), Err(Error::Unexpected));
    assert_eq!(length(255, 42), Err(Error::Unexpected));
}
