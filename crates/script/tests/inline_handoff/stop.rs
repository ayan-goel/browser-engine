use super::*;
use std::io::{self, Write};

#[derive(Default)]
struct Output {
    bytes: Vec<u8>,
    longest: usize,
    flushed: bool,
    short: bool,
    split_body: bool,
}

impl Write for Output {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.longest = self.longest.max(buf.len());
        let n = if self.short || (self.split_body && self.bytes.len() == HEADER) {
            1
        } else {
            buf.len()
        };
        self.bytes.extend_from_slice(&buf[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flushed = true;
        Ok(())
    }
}

#[test]
fn cancellation_between_short_writes_stops_at_every_byte() {
    let (_, packet) = packet(BODY);
    for cut in 0..=packet.len() {
        let mut broker = Broker::public();
        let (_target, _, offer) = candidate(&mut broker, BODY);
        let ready = offer.binding().ready();
        let mut out = Output {
            short: true,
            ..Output::default()
        };
        let awaiting = offer.send_while(&broker, &ready, &mut out, |sent| sent < cut);
        assert!(awaiting.is_none(), "{cut}");
        assert_eq!(out.bytes, &packet[..cut]);
        assert!(!out.flushed);
    }
}

#[test]
fn cancellation_after_flush_does_not_create_a_receiver() {
    let mut broker = Broker::public();
    let (_target, _, offer) = candidate(&mut broker, BODY);
    let ready = offer.binding().ready();
    let mut out = Output::default();
    let mut saw_end = false;
    let awaiting = offer.send_while(&broker, &ready, &mut out, |sent| {
        sent < HEADER + BODY.len() || !std::mem::replace(&mut saw_end, true)
    });
    assert!(out.flushed);
    assert!(awaiting.is_none());
}

#[test]
fn a_full_opening_is_chunked_even_when_the_writer_accepts_every_byte() {
    let body = vec![b'x'; 65536];
    let mut broker = Broker::public();
    let (_target, _, offer) = candidate(&mut broker, &body);
    let ready = offer.binding().ready();
    let mut out = Output::default();
    assert!(offer.send(&broker, &ready, &mut out).is_some());
    assert!(out.longest <= 4096);
    assert_eq!(&out.bytes[HEADER..], body);
    assert!(out.flushed);
}

#[test]
fn a_short_write_cannot_skip_the_first_body_checkpoint() {
    let mut broker = Broker::public();
    let (_target, _, offer) = candidate(&mut broker, &[b'x'; 8192]);
    let ready = offer.binding().ready();
    let mut out = Output {
        split_body: true,
        ..Output::default()
    };
    let cut = HEADER + 4096;
    let awaiting = offer.send_while(&broker, &ready, &mut out, |sent| {
        // Only the first body byte is short. The next call can fill
        // the entire offered slice and must still stop at the boundary.
        sent < cut
    });
    assert!(awaiting.is_none());
    assert_eq!(out.bytes.len(), cut);
    assert!(!out.flushed);
}

#[test]
fn a_zero_or_interrupted_write_is_terminal() {
    struct Failed {
        interrupt: bool,
        attempted: bool,
    }
    impl Write for Failed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            assert!(!self.attempted);
            self.attempted = true;
            if self.interrupt {
                return Err(io::ErrorKind::Interrupted.into());
            }
            Ok(0)
        }
        fn flush(&mut self) -> io::Result<()> {
            panic!("unexpected flush")
        }
    }
    for interrupt in [false, true] {
        let mut broker = Broker::public();
        let (_target, _, offer) = candidate(&mut broker, BODY);
        let ready = offer.binding().ready();
        let mut out = Failed {
            interrupt,
            attempted: false,
        };
        assert!(offer.send(&broker, &ready, &mut out).is_none());
        assert!(out.attempted);
    }
}
