//! Offline build check for the initial security data sealed into the broker.
#![forbid(unsafe_code)]
use std::io::{self, Read};
use std::process::ExitCode;

fn main() -> ExitCode {
    // 16 MiB of lists, 4 MiB of logs, up to 128 issuer certificates
    // and bounded headers. Read one more byte to detect oversize input.
    const MAX: u64 = 29 << 20;
    let mut bytes = Vec::new();
    if io::stdin().take(MAX + 1).read_to_end(&mut bytes).is_err()
        || bytes.len() as u64 > MAX
        || tls::SecurityState::install(&bytes).is_err()
    {
        eprintln!("Missing or invalid browser issuer history");
        return ExitCode::FAILURE;
    }
    println!("Verified initial issuer lists and transparency logs");
    if tls::BrowserTrust::from_seed(&bytes).is_err() {
        println!("Page access requires a successful update before DNS");
    }
    ExitCode::SUCCESS
}
