use super::*;
use std::io::{Read, Write};
use std::time::{Duration, Instant};

#[test]
#[allow(unsafe_code)]
fn an_inheritable_writer_stays_out_of_a_live_child() {
    let (mut reader, writer) = io::pipe().unwrap();
    // SAFETY: These integer fcntl calls affect only the synthetic pipe.
    // No other operation borrows the writer during this change.
    unsafe {
        assert_eq!(libc::fcntl(writer.as_raw_fd(), libc::F_SETFD, 0), 0);
        assert_eq!(libc::fcntl(writer.as_raw_fd(), libc::F_GETFD), 0);
    }
    nonblocking(&reader);
    assert_eq!(
        reader.read(&mut [0]).unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    let (owner, mut input, mut output, mut diagnostics) =
        launch(Path::new("/bin/cat"), []).unwrap();
    drop(writer);
    let empty = reader.read(&mut [0]);
    // A successful echo after the observation proves that exit did not
    // close the unrelated writer. No document bytes enter this control.
    input.write_all(b"live").unwrap();
    drop(input);
    assert!(owner.terminal(deadline).status.success());
    let mut echo = Vec::new();
    output.read_to_end(&mut echo).unwrap();
    assert_eq!(&echo, b"live");
    assert_eq!(diagnostics.read(&mut [0]).unwrap(), 0);
    assert_eq!(empty.unwrap(), 0);
}

#[test]
fn standard_stream_sources_must_be_distinct_and_above_stderr() {
    assert!(valid([3, 4, 5]));
    for fds in [
        [0, 4, 5],
        [3, 1, 5],
        [3, 4, 2],
        [3, 3, 4],
        [3, 4, 3],
        [3, 4, 4],
    ] {
        assert!(!valid(fds));
    }
}

#[allow(unsafe_code)]
fn nonblocking(reader: &PipeReader) {
    // SAFETY: Only the test owns this live pipe end. Nonblocking reads
    // distinguish EOF from an idle writer without relying on scheduling.
    unsafe {
        let flags = libc::fcntl(reader.as_raw_fd(), libc::F_GETFL);
        assert!(flags >= 0);
        assert_eq!(
            libc::fcntl(reader.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK),
            0
        );
    }
}

#[test]
fn dropping_the_owner_closes_an_idle_child_before_input_eof() {
    let (owner, input, mut output, mut errors) = launch(Path::new("/bin/cat"), []).unwrap();
    nonblocking(&output);
    nonblocking(&errors);
    assert_eq!(
        output.read(&mut [0]).unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
    drop(owner);
    assert_eq!(output.read(&mut [0]).unwrap(), 0);
    assert_eq!(errors.read(&mut [0]).unwrap(), 0);
    drop(input);
}

#[test]
fn stop_reports_the_signal_of_the_owned_child() {
    use std::os::unix::process::ExitStatusExt;
    let deadline = Instant::now() + Duration::from_secs(5);
    let (mut owner, input, _output, _errors) = launch(Path::new("/bin/cat"), []).unwrap();
    assert!(owner.stop());
    assert_eq!(
        owner.terminal(deadline).status.signal(),
        Some(libc::SIGKILL)
    );
    drop(input);
}
