//! Development-only positive controls and verification of the signed test worker.
#![deny(unsafe_code)]

use protocol::{Error, Failure, FixtureTab, Operation, Request};
use std::fs;
use std::io::Read;
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

#[path = "../tests/support/color.rs"]
mod color;

#[cfg(target_os = "macos")]
#[path = "sandbox-check/usage.rs"]
mod usage;

fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    #[cfg(target_os = "macos")]
    if args.len() == 5 {
        return usage::sample(
            Path::new(&args[1]),
            Path::new(&args[2]),
            args[3].to_str().unwrap(),
            args[4].to_str().unwrap(),
        );
    }
    assert_eq!(args.len(), 3);
    let worker = Path::new(&args[1]);
    let root = Path::new(&args[2]);

    // A denial counts only if the same user can open both synthetic files
    // for reading and writing, and the exact loopback endpoint is listening.
    fs::create_dir(root.join("profile")).unwrap();
    for name in ["document", "profile/history"] {
        let mut options = fs::OpenOptions::new();
        options.read(true).write(true);
        options
            .clone()
            .create_new(true)
            .open(root.join(name))
            .unwrap();
        options.open(root.join(name)).unwrap();
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let control = TcpStream::connect_timeout(&address, Duration::from_secs(1)).unwrap();
    let (_, peer) = listener.accept().unwrap();
    assert_eq!(peer, control.local_addr().unwrap());
    println!("File, profile and loopback controls passed");

    let mut child = Command::new(worker)
        .arg("--sandbox-probe")
        .arg(root)
        .arg(address.port().to_string())
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // Accept exactly six fixed results. Bound this test-only channel too,
    // so an unexpected worker cannot stream unlimited diagnostics.
    let expected = concat!(
        "file read denied\nfile write denied\n",
        "profile read denied\nprofile write denied\n",
        "connect denied\nlisten denied\n"
    );
    let mut report = Vec::new();
    let result = child
        .stdout
        .take()
        .unwrap()
        .take(expected.len() as u64 + 1)
        .read_to_end(&mut report);
    if result.is_err() || report.len() > expected.len() {
        let _ = child.kill();
    }
    let status = child.wait().unwrap();
    result.unwrap();
    assert!(status.success(), "probe exit {status:?}");
    assert_eq!(report, expected.as_bytes());
    print!("{expected}");
    #[cfg(target_os = "macos")]
    check_storage(worker, root);
    #[cfg(target_os = "macos")]
    check_cpu(worker);
    exercise_layout(worker);
    color::check(worker);
}

fn exercise_layout(worker: &Path) {
    // A worker that cannot launch or exchange pipe data is not isolation evidence.
    let mut tab = FixtureTab::new(1, worker).unwrap();
    let id = Operation::new(1, 2, 3).unwrap();
    let request = Request {
        width: 60,
        html: b"<body style='margin:0;line-height:24px'>one &amp; two<script>hidden</script>"
            .to_vec(),
    };
    tab.start(id, request).unwrap();
    tab.finish(id).unwrap();
    let frame = tab.frame().unwrap();
    assert_eq!(frame.height, 48.);
    assert_eq!(frame.runs.len(), 2);
    assert_eq!(frame.runs[0].text, "one &");
    assert_eq!(frame.runs[1].text, "two");
    assert_eq!(frame.runs[1].y, 24.);
    println!("Signed worker returned two 24 px lines");

    let stopped = Operation::new(1, 3, 4).unwrap();
    let failed = Operation::new(1, 4, 5).unwrap();
    let recovered = Operation::new(1, 5, 6).unwrap();
    let request = || Request {
        width: 320,
        html: b"recovered".to_vec(),
    };
    tab.start(stopped, request()).unwrap();
    tab.cancel(stopped).unwrap();
    assert_eq!(tab.finish(stopped), Err(Error::Unauthorized));
    let deep = Request {
        width: 320,
        html: "<div>".repeat(257).into_bytes(),
    };
    tab.start(failed, deep).unwrap();
    assert_eq!(tab.finish(failed), Err(Error::Rejected(Failure::Document)));
    assert_eq!(tab.frame().unwrap().runs[0].text, "one &");
    tab.start(recovered, request()).unwrap();
    tab.finish(recovered).unwrap();
    assert_eq!(tab.frame().unwrap().runs[0].text, "recovered");
    println!("Signed cancellation, failure preservation and manual recovery passed");
}

#[cfg(target_os = "macos")]
fn check_storage(worker: &Path, root: &Path) {
    use std::os::unix::process::ExitStatusExt;

    let nonce = root.extension().unwrap();
    let launch = |mode: &str| {
        Command::new(worker)
            .arg(mode)
            .arg(nonce)
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    };
    let mut child = launch("--create-marker");
    // Never remove an existing marker if exclusive creation failed.
    let mut ack = [0; 8];
    let received = child.stdout.take().unwrap().read_exact(&mut ack);
    let writer = child.wait().unwrap();
    received.unwrap();
    assert_eq!(&ack, b"created\n");
    // A second process checks and removes the marker even on unexpected success.
    let reader = launch("--inspect-marker").wait().unwrap();
    assert_eq!(
        writer.signal(),
        Some(libc::SIGXFSZ),
        "growth test {writer:?}"
    );
    assert!(reader.success(), "marker check {reader:?}");
    println!("File growth stopped, empty marker shared across launches and removed");
}

#[cfg(target_os = "macos")]
fn check_cpu(worker: &Path) {
    use std::os::unix::process::ExitStatusExt;

    let status = Command::new(worker)
        .arg("--cpu-probe")
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert_eq!(status.signal(), Some(libc::SIGXCPU), "CPU probe {status:?}");
    println!("Signed fixture CPU probe stopped by SIGXCPU");
}
