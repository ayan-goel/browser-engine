use resources::{DocumentBudget, HttpError, ResponseDecoder};

const MIB: usize = 1024 * 1024;
const LIMIT: usize = 64 * MIB;
const HEAD: &[u8] = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";

#[test]
fn only_a_validated_header_block_ends_the_header_wait() {
    for cut in 0..HEAD.len() {
        let mut response = ResponseDecoder::new();
        response.push(&HEAD[..cut]).unwrap();
        assert!(!response.headers_received());
        assert!(!response.push(&HEAD[cut..]).unwrap());
        assert!(response.headers_received());
    }
    let mut response = ResponseDecoder::new();
    assert!(response.push(b"HTTP/1.1 204 Empty\r\n\r\n").unwrap());
    assert!(response.headers_received());
    assert_eq!(response.push(b"x"), Err(HttpError::Surplus));
    assert!(!response.headers_received());
}

#[test]
fn partial_and_failed_payloads_count_but_framing_does_not() {
    let mut budget = DocumentBudget::default();
    let mut first = ResponseDecoder::new();
    first.push_for_document(HEAD, &mut budget).unwrap();
    first.push_for_document(b"4\r\nab", &mut budget).unwrap();
    first.cancel();
    let mut second = ResponseDecoder::new();
    let invalid = b"HTTP/1.1 302 Moved\r\nContent-Length: 1\r\n\r\nxy";
    assert_eq!(
        second.push_for_document(invalid, &mut budget),
        Err(HttpError::Surplus)
    );
    assert_eq!(budget.used(), 3);
}

#[test]
fn interleaved_responses_cannot_spend_the_same_remaining_byte() {
    let mut budget = DocumentBudget::default();
    let part = vec![0; 8 * MIB];
    for _ in 0..7 {
        let mut response = ResponseDecoder::new();
        let head = b"HTTP/1.1 200 OK\r\nContent-Length: 8388608\r\n\r\n";
        response.push_for_document(head, &mut budget).unwrap();
        assert!(response.push_for_document(&part, &mut budget).unwrap());
        assert_eq!(response.finish().unwrap().body.len(), part.len());
    }
    let mut a = ResponseDecoder::new();
    let mut b = ResponseDecoder::new();
    a.push_for_document(HEAD, &mut budget).unwrap();
    a.push_for_document(b"800000\r\n", &mut budget).unwrap();
    a.push_for_document(&part[1..], &mut budget).unwrap();
    assert_eq!(budget.used(), LIMIT - 1);
    b.push_for_document(HEAD, &mut budget).unwrap();
    b.push_for_document(b"1\r\nx\r\n0\r\n\r\n", &mut budget)
        .unwrap();
    assert_eq!(budget.used(), LIMIT);
    assert_eq!(
        a.push_for_document(b"x", &mut budget),
        Err(HttpError::DocumentLimit)
    );
    assert_eq!(a.finish().unwrap_err(), HttpError::DocumentLimit);
    assert_eq!(b.finish().unwrap().body, b"x");
    assert_eq!(budget.used(), LIMIT);
    assert_eq!(DocumentBudget::default().used(), 0);
}
