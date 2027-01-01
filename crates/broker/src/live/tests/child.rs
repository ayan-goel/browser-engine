//! The child's private pipe with synthetic lookups.
use super::local::{Lent, lent};
use super::*;

const DENIED: u8 = 0x40 | 9;
const POLICY: u8 = 0x40 | 11;
const CERTIFICATE: u8 = 0x40 | 15;

fn frame(target: &str) -> Vec<u8> {
    let mut bytes = b"BR\x03\x01".to_vec();
    for id in [7u64, 3, 1] {
        bytes.extend(id.to_le_bytes());
    }
    bytes.extend((target.len() as u32).to_le_bytes());
    bytes.extend(target.as_bytes());
    bytes
}

/// Send one document request and return the reply tag and the lookups.
fn ask(target: &str, answers: &[&str], wall: fn() -> SystemTime) -> (u8, Vec<String>) {
    let listener = listen();
    listener.set_nonblocking(true).unwrap();
    let io = Lent {
        answers: answers.iter().map(|a| a.parse().unwrap()).collect(),
        ..lent(&listener, &|| false)
    };
    let mut output = Vec::new();
    let input = frame(target);
    serve([7, 3], input.as_slice(), &mut output, &|| false, wall, &io).unwrap();
    let seen = io.seen.into_inner().unwrap();
    assert!(seen.pins.is_empty());
    assert!(listener.accept().is_err());
    assert_eq!(output.len(), 32);
    assert_eq!(output[4..28], input[4..28]);
    assert_eq!(output[28..], [0; 4]);
    (output[3], seen.lookups)
}

#[test]
fn forbidden_destinations_are_denied_without_a_lookup() {
    for target in [
        "https://127.0.0.1/",
        "https://192.168.0.1/admin",
        "https://93.184.216.34/",
        "https://[2606:4700::1111]/",
        "https://user:pass@example.org/",
        "https://printer.local/",
        "http://example.org/",
        "fixture://reader/index.html",
        "https://example.org/#fragment",
    ] {
        let (tag, lookups) = ask(target, &[PUBLIC_PIN], plausible);
        assert_eq!((tag, lookups.len()), (DENIED, 0), "{target}");
    }
}

#[test]
fn a_query_is_admitted_and_local_answers_or_a_bad_clock_still_fail() {
    let target = "https://example.org/read?id=7";
    let (tag, lookups) = ask(target, &["127.0.0.1"], plausible);
    assert_eq!((tag, lookups), (POLICY, vec!["example.org".to_owned()]));
    let (tag, lookups) = ask(target, &[PUBLIC_PIN], || UNIX_EPOCH);
    assert_eq!((tag, lookups.len()), (CERTIFICATE, 0));
}

#[test]
fn a_vanished_owner_stops_the_child_before_any_lookup() {
    let listener = listen();
    let io = lent(&listener, &|| true);
    let mut output = Vec::new();
    let input = frame("https://example.org/");
    let gone = || true;
    serve([7, 3], input.as_slice(), &mut output, &gone, plausible, &io).unwrap();
    assert_eq!(output[3], 0x40 | 13);
    let seen = io.seen.into_inner().unwrap();
    assert!(seen.lookups.is_empty() && seen.pins.is_empty());
}

#[test]
fn a_launch_without_exact_arguments_is_refused() {
    for args in [
        &[][..],
        &["--child", "7"],
        &["--child", "x", "3"],
        &["--serve", "7", "3"],
    ] {
        let args = args.iter().map(|a| (*a).to_owned());
        assert_eq!(super::super::main(args), ExitCode::FAILURE);
    }
}

#[test]
fn the_limits_come_first_and_a_failed_limit_ends_the_launch() {
    let exact = ["--child", "7", "3"].map(str::to_owned);
    let tried = std::cell::Cell::new(0);
    let limit = |installed| {
        tried.set(tried.get() + 1);
        installed
    };
    assert_eq!(super::super::admit(&exact, || limit(true)), Some([7, 3]));
    assert_eq!(super::super::admit(&exact, || limit(false)), None);
    assert_eq!(tried.get(), 2);
    // Another launch never reaches them, so it changes nothing about itself.
    let other = ["--serve", "7", "3"].map(str::to_owned);
    assert_eq!(super::super::admit(&other, || limit(true)), None);
    assert_eq!(super::super::admit(&exact[..2], || limit(true)), None);
    assert_eq!(tried.get(), 2);
}

#[test]
fn a_name_without_addresses_is_reported_as_dns() {
    let (tag, lookups) = ask("https://absent.example.org/", &[], plausible);
    assert_eq!((tag, lookups.len()), (0x40 | 19, 1));
}

#[test]
fn failed_startup_data_returns_a_certificate_error_without_dns() {
    for host in ["one.test", "two.test"] {
        let listener = listen();
        let mut io = local(&listener, &|| false);
        let input = frame(&format!("https://{host}/article"));
        let mut output = Vec::new();
        let stale = tls::BrowserTrust::from_seed(b"bad");
        super::super::browser::serve(
            [7, 3],
            input.as_slice(),
            &mut output,
            &|| false,
            plausible,
            stale,
            &mut io,
        )
        .unwrap();
        assert!(io.lookups.is_empty() && io.pins.is_empty());
        assert_eq!(output.len(), 32);
        assert_eq!(output[3], CERTIFICATE);
        assert_eq!(output[4..28], input[4..28]);
        assert_eq!(output[28..], [0; 4]);
    }
}
