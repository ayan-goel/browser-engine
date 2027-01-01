//! Real sockets against this process's own loopback listeners. The test
//! authority refuses every other address before a socket exists.
use super::*;
use std::net::{Ipv4Addr, Ipv6Addr, TcpListener};
#[cfg(not(target_os = "macos"))]
use std::os::fd::AsRawFd;
use std::sync::mpsc;
use std::thread;
use std::time::Instant;

const LONG: Duration = Duration::from_secs(5);
const SHORT: Duration = Duration::from_millis(200);
// One 50 ms slice plus room for a loaded machine. Far below any deadline
// that would hide a wait which ignores the stop.
const PROMPT: Duration = Duration::from_millis(1000);

fn never() -> bool {
    false
}

fn listen() -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    (listener, address)
}

fn elapsed<T>(work: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let result = work();
    (result, start.elapsed())
}

/// Run one blocking step twice: to its own deadline, then with a stop raised
/// partway through a much longer wait.
fn deadline_and_stop(mut step: impl FnMut(Duration, &(dyn Fn() -> bool + Sync)) -> io::Result<()>) {
    let (result, time) = elapsed(|| step(SHORT, &never));
    assert_eq!(result.unwrap_err().kind(), ErrorKind::TimedOut);
    assert!((SHORT..SHORT + PROMPT).contains(&time), "{time:?}");

    let begun = Instant::now();
    let stopped = || begun.elapsed() >= SHORT;
    let (result, time) = elapsed(|| step(LONG, &stopped));
    assert_eq!(result.unwrap_err().kind(), ErrorKind::Interrupted);
    assert!((SHORT..SHORT + PROMPT).contains(&time), "{time:?}");
}

#[test]
fn the_production_authority_is_single_and_refuses_unlisted_peers() {
    let (listener, address) = listen();
    listener.set_nonblocking(true).unwrap();
    let authority = Authority::claim().unwrap();
    assert!(Authority::claim().is_none());
    let mut sockets = Sockets::new(authority, &never);
    let six = SocketAddr::from((Ipv6Addr::LOCALHOST, address.port()));
    let private = "192.168.1.1:443".parse().unwrap();
    let mapped = "[::ffff:127.0.0.1]:443".parse().unwrap();
    for peer in [address, six, private, mapped] {
        let error = sockets.connect(peer, LONG).err().unwrap();
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    }
    // The listener is live, so an attempted connection would be waiting.
    let waiting = listener.accept().unwrap_err();
    assert_eq!(waiting.kind(), ErrorKind::WouldBlock);
    let mut control = Sockets::new(Authority::loopback(), &never);
    let _stream = control.connect(address, LONG).unwrap();
    poll::wait(&listener, Interest::Read, LONG, &never).unwrap();
    listener.accept().unwrap();
}

#[test]
fn the_test_authority_cannot_leave_this_machine() {
    let mut sockets = Sockets::new(Authority::loopback(), &never);
    for peer in ["93.184.216.34:443", "[2606:4700::1111]:443", "10.0.0.1:443"] {
        let error = sockets.connect(peer.parse().unwrap(), LONG).err().unwrap();
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    }
}

#[test]
fn both_families_transfer_and_report_the_kernel_peer_and_eof() {
    for host in ["127.0.0.1:0", "[::1]:0"] {
        let listener = TcpListener::bind(host).unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut peer, _) = listener.accept().unwrap();
            let mut bytes = [0; 4];
            peer.read_exact(&mut bytes).unwrap();
            peer.write_all(&bytes).unwrap();
        });
        let mut sockets = Sockets::new(Authority::loopback(), &never);
        let mut stream = sockets.connect(address, LONG).unwrap();
        assert_eq!(stream.peer_addr().unwrap(), address);
        assert_eq!(stream.send(b"ping", LONG).unwrap(), 4);
        let mut bytes = [0; 8];
        assert_eq!(stream.receive(&mut bytes, LONG).unwrap(), (4, address));
        assert_eq!(&bytes[..4], b"ping");
        server.join().unwrap();
        // The peer is gone. An orderly close still arrives as zero bytes.
        assert_eq!(stream.receive(&mut bytes, LONG).unwrap(), (0, address));
    }
}

#[test]
fn a_refused_connection_fails_at_once_without_another_attempt() {
    let (listener, address) = listen();
    drop(listener);
    let mut sockets = Sockets::new(Authority::loopback(), &never);
    let (result, time) = elapsed(|| sockets.connect(address, LONG).err().unwrap());
    assert_eq!(result.kind(), ErrorKind::ConnectionRefused);
    assert!(time < PROMPT, "{time:?}");
}

/// Call back with a loopback address whose handshake never completes, which
/// is how an unresponsive public host looks from here.
#[cfg(target_os = "macos")]
fn with_unanswered_address(work: impl FnOnce(SocketAddr)) {
    // Darwin resets a full queue instead of ignoring it. It does route every
    // 127/8 address to lo0 and drops those that no interface owns.
    work("127.0.0.2:443".parse().unwrap());
}

#[cfg(not(target_os = "macos"))]
#[allow(unsafe_code)]
fn with_unanswered_address(work: impl FnOnce(SocketAddr)) {
    let (listener, address) = listen();
    // Shrink the queue and fill it. Linux then ignores further handshakes.
    // SAFETY: listen changes only the queue length of our live listener.
    assert_eq!(unsafe { libc::listen(listener.as_raw_fd(), 1) }, 0);
    let mut sockets = Sockets::new(Authority::loopback(), &never);
    let mut held = Vec::new();
    while let Ok(stream) = sockets.connect(address, SHORT) {
        held.push(stream);
        assert!(held.len() < 64, "the listener never stopped answering");
    }
    work(address);
}

#[test]
fn a_stalled_connect_honours_its_deadline_and_a_stop() {
    with_unanswered_address(|address| {
        deadline_and_stop(|wait, stopped| {
            let mut sockets = Sockets::new(Authority::loopback(), stopped);
            sockets.connect(address, wait).map(drop)
        });
    });
}

#[test]
fn a_silent_peer_stalls_reads_and_a_full_buffer_stalls_writes() {
    let (listener, address) = listen();
    deadline_and_stop(|wait, stopped| {
        let mut sockets = Sockets::new(Authority::loopback(), stopped);
        let mut stream = sockets.connect(address, LONG)?;
        let _silent = listener.accept().unwrap();
        stream.receive(&mut [0; 8], wait).map(drop)
    });
    deadline_and_stop(|wait, stopped| {
        let mut sockets = Sockets::new(Authority::loopback(), stopped);
        let mut stream = sockets.connect(address, LONG)?;
        let _deaf = listener.accept().unwrap();
        // Fill the buffers of a peer that never reads. Only the write that
        // finds them full waits, so each run measures one stalled call.
        loop {
            stream.send(&[0; 1 << 16], wait)?;
        }
    });
}

#[test]
fn a_closed_request_pipe_is_noticed_even_with_unread_bytes() {
    let (reader, mut writer) = io::pipe().unwrap();
    assert!(!poll::hung_up(&reader));
    writer.write_all(b"next").unwrap();
    assert!(!poll::hung_up(&reader));
    let (sent, done) = mpsc::channel();
    let owner = thread::spawn(move || {
        thread::sleep(SHORT);
        drop(writer);
        sent.send(Instant::now()).unwrap();
    });
    let (_listener, address) = listen();
    let stopped = || poll::hung_up(&reader);
    let mut sockets = Sockets::new(Authority::loopback(), &stopped);
    let mut stream = sockets.connect(address, LONG).unwrap();
    let error = stream.receive(&mut [0; 8], LONG).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Interrupted);
    assert!(done.recv().unwrap().elapsed() < PROMPT);
    owner.join().unwrap();
}
