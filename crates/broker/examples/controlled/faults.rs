//! Deliberate misbehavior of the real child. Only a build with `--cfg test`
//! contains these paths, and only a signed study launches such a build.
use std::io::Write;
use std::time::Duration;

/// Kept in every build that has these faults. The study checks that the
/// ordinary child does not contain it.
const MARK: &str = "BR-fault";

pub(super) fn run(path: &str) {
    match path {
        // Leave without an answer.
        "/quit.png" => {
            eprintln!("{MARK}");
            std::process::exit(7);
        }
        // Answer the first request again while the second one waits.
        "/stale.png" => {
            let mut header = [0; 32];
            header[..4].copy_from_slice(b"BR\x03\xc9");
            for (n, value) in std::env::args().skip(2).chain(["1".into()]).enumerate() {
                let value: u64 = value.parse().unwrap();
                header[4 + n * 8..][..8].copy_from_slice(&value.to_le_bytes());
            }
            let mut output = std::io::stdout().lock();
            output.write_all(&header).unwrap();
            output.flush().unwrap();
            std::thread::sleep(Duration::from_secs(5));
            std::process::exit(1);
        }
        // Only the kernel's CPU limit or the owner can end this one.
        "/spin.png" => {
            super::marker::resist_term();
            loop {
                std::hint::spin_loop();
            }
        }
        // Touch every page so the high-water mark really passes 256 MiB.
        "/fill.png" => {
            let held = vec![1u8; 300 << 20];
            std::hint::black_box(&held);
            std::thread::sleep(Duration::from_secs(5));
            std::process::exit(1);
        }
        _ => {}
    }
}
