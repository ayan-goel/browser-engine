use super::*;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

pub(super) fn sent(b: &mut Broker) -> (Destination, RequestId, handoff::Awaiting, Vec<u8>) {
    let (target, id, offer) = candidate(b, BODY);
    let binding = offer.binding();
    let awaiting = offer.send(b, &binding.ready(), &mut Vec::new()).unwrap();
    let mut bytes = binding.frame_header().to_vec();
    bytes.resize(HEADER + 320 * 240 * 4, 42);
    (target, id, awaiting, bytes)
}

#[test]
fn frame_waits_for_successful_exit_and_current_document() {
    for status in [0, 1 << 8, 9] {
        let mut b = Broker::public();
        let (target, _, awaiting, bytes) = sent(&mut b);
        let frame = awaiting.read(&bytes[..]).unwrap();
        let pixels = frame.release(&b, target, ExitStatus::from_raw(status));
        assert_eq!(pixels.is_some(), status == 0);
        if let Some(pixels) = pixels {
            assert!(pixels == bytes[HEADER..]);
        }
    }
    let mut b = Broker::public();
    let (target, id, awaiting, bytes) = sent(&mut b);
    let frame = awaiting.read(&bytes[..]).unwrap();
    b.close(id.document()).unwrap();
    assert!(frame.release(&b, target, ExitStatus::from_raw(0)).is_none());
}

#[test]
fn wrong_header_short_and_surplus_frames_are_terminal() {
    for index in 0..HEADER {
        let mut b = Broker::public();
        let (_target, _, awaiting, mut bytes) = sent(&mut b);
        bytes[index] ^= 1;
        assert!(awaiting.read(&bytes[..]).is_none(), "{index}");
    }
    for delta in [-1, 1] {
        let mut b = Broker::public();
        let (_target, _, awaiting, mut bytes) = sent(&mut b);
        bytes.resize(bytes.len().checked_add_signed(delta).unwrap(), 0);
        assert!(awaiting.read(&bytes[..]).is_none());
    }
}

#[test]
fn frame_size_uses_device_pixels_and_is_bounded() {
    for (axis, bytes) in [(1, 4), (2048, 16 << 20)] {
        let binding = Binding::new(View::new(1, 2, axis, axis, 3).unwrap(), 3, 19).unwrap();
        assert_eq!(binding.pixel_bytes(), bytes);
        let header = binding.frame_header();
        assert_eq!(&header[..4], b"BJF1");
        assert_eq!(&header[28..32], &(bytes as u32).to_le_bytes());
    }
}

struct Short<'a> {
    bytes: &'a [u8],
    largest: usize,
    eof: bool,
}

impl std::io::Read for Short<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.largest = self.largest.max(buf.len());
        let n = buf.len().min(13).min(self.bytes.len());
        buf[..n].copy_from_slice(&self.bytes[..n]);
        self.bytes = &self.bytes[n..];
        self.eof = n == 0;
        Ok(n)
    }
}

#[test]
fn frame_stop_after_short_reads_discards_every_partial_reply() {
    for cut in [
        0,
        13,
        HEADER,
        HEADER + 13,
        HEADER + 65536,
        HEADER + 320 * 240 * 4,
    ] {
        let mut b = Broker::public();
        let (_target, _, awaiting, bytes) = sent(&mut b);
        let mut input = Short {
            bytes: &bytes,
            largest: 0,
            eof: false,
        };
        assert!(awaiting.read_while(&mut input, |n| n < cut).is_none());
        assert_eq!(input.bytes.len(), bytes.len() - cut);
        assert!(!input.eof);
    }
}

#[test]
fn frame_stop_during_eof_still_refuses_a_complete_frame() {
    let mut b = Broker::public();
    let (_target, _, awaiting, bytes) = sent(&mut b);
    let mut input = Short {
        bytes: &bytes,
        largest: 0,
        eof: false,
    };
    let mut end = false;
    let frame = awaiting.read_while(&mut input, |n| {
        n != bytes.len() || !std::mem::replace(&mut end, true)
    });
    assert!(input.eof && frame.is_none());
}

#[test]
fn frame_chunks_preserve_all_pixels_after_short_reads() {
    let mut b = Broker::public();
    let (target, _, awaiting, bytes) = sent(&mut b);
    let mut input = Short {
        bytes: &bytes,
        largest: 0,
        eof: false,
    };
    let frame = awaiting.read(&mut input).unwrap();
    assert!(input.eof && input.largest <= 65536);
    let pixels = frame.release(&b, target, ExitStatus::from_raw(0)).unwrap();
    assert!(pixels == bytes[HEADER..]);
}
