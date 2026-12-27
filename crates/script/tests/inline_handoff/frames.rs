use super::*;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

fn sent(b: &mut Broker) -> (RequestId, handoff::Awaiting, Vec<u8>) {
    let (id, offer) = candidate(b, BODY);
    let binding = offer.binding();
    let awaiting = offer.send(b, &binding.ready(), &mut Vec::new()).unwrap();
    let mut bytes = binding.frame_header().to_vec();
    bytes.resize(HEADER + 320 * 240 * 4, 42);
    (id, awaiting, bytes)
}

#[test]
fn frame_waits_for_successful_exit_and_current_document() {
    for status in [0, 1 << 8, 9] {
        let mut b = Broker::public();
        let (_, awaiting, bytes) = sent(&mut b);
        let frame = awaiting.read(&bytes[..]).unwrap();
        let pixels = frame.release(&b, ExitStatus::from_raw(status));
        assert_eq!(pixels.is_some(), status == 0);
        if let Some(pixels) = pixels {
            assert!(pixels == bytes[HEADER..]);
        }
    }
    let mut b = Broker::public();
    let (id, awaiting, bytes) = sent(&mut b);
    let frame = awaiting.read(&bytes[..]).unwrap();
    b.close(id.document()).unwrap();
    assert!(frame.release(&b, ExitStatus::from_raw(0)).is_none());
}

#[test]
fn wrong_header_short_and_surplus_frames_are_terminal() {
    for index in 0..HEADER {
        let mut b = Broker::public();
        let (_, awaiting, mut bytes) = sent(&mut b);
        bytes[index] ^= 1;
        assert!(awaiting.read(&bytes[..]).is_none(), "{index}");
    }
    for delta in [-1, 1] {
        let mut b = Broker::public();
        let (_, awaiting, mut bytes) = sent(&mut b);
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
