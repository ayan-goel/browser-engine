//! Test executable only. Never package this reference server with the reader.
#![deny(unsafe_code)]

#[path = "controlled/checks.rs"]
mod checks;
#[cfg(test)]
#[path = "controlled/faults.rs"]
mod faults;
#[path = "controlled/fixtures.rs"]
mod fixtures;
#[path = "controlled/marker.rs"]
#[allow(unsafe_code)]
mod marker;
#[path = "controlled/recheck.rs"]
mod recheck;
#[path = "../tests/support/mod.rs"]
#[expect(
    dead_code,
    reason = "The shared driver harness also defines independent fault cases."
)]
mod support;

use broker::{Controls, Outcome, ipc};
use recheck::Recheck;
use resources::broker::{Broker, Dispatch};
use std::io;
use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Instant;
use support::{Fault, Memory, Peer};

pub(crate) fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    // Cargo forwards test filters to harness-free examples. Run the whole
    // self-check in that case and keep child launch syntax exact.
    if args.is_empty() || (cfg!(test) && args[0] != "--child") {
        checks::run();
        return ExitCode::SUCCESS;
    }
    child(&args, false)
}

/// Serve one document over the private pipe. `public` selects the app's
/// wire and rules. The peers stay synthetic and in memory either way.
pub(crate) fn child(args: &[String], public: bool) -> ExitCode {
    if let [mode, tab, document] = args {
        if mode == "--child" {
            if !ipc::guard::install() {
                return ExitCode::FAILURE;
            }
            #[cfg(test)]
            marker::check_stdio();
            // Each hop gets a separate pair on an exclusive memory channel.
            // At most 65 requests with six hops each fit well within u16.
            let mut next = 0u16;
            let mut recheck = None;
            let drive = |broker: &mut Broker, work: Dispatch, start: &Instant| {
                if next == 0 {
                    recheck = Recheck::start(&work);
                }
                let probe = recheck.as_ref().filter(|_| work.kind.is_none());
                next += 2;
                deliver(broker, work, start, [next - 1, next], probe)
            };
            let tab = tab.parse().unwrap_or(0);
            let document = document.parse().unwrap_or(0);
            let (input, output) = (io::stdin().lock(), io::stdout().lock());
            let result = if public {
                ipc::serve_public(tab, document, input, output, drive)
            } else {
                ipc::serve(tab, document, input, output, drive)
            };
            if result.is_ok() {
                return ExitCode::SUCCESS;
            }
        }
    }
    ExitCode::FAILURE
}

fn deliver(
    broker: &mut Broker,
    work: Dispatch,
    start: &Instant,
    ids: [u16; 2],
    probe: Option<&Recheck>,
) -> Outcome {
    let path = work.url.request_target();
    let origin = work.url.origin();
    if origin.host() != "fixture.test" {
        // One synthetic host exists. Only the public rules get this far
        // with another name, and it must look like an unknown one.
        broker.transport_failed(work.ticket).unwrap();
        return Outcome {
            result: Err(broker::Error::Lookup(io::ErrorKind::NotFound)),
            other_timeouts: vec![],
        };
    }
    let peer_port = origin.port().unwrap();
    let authority = origin.authority().to_string();
    if path == "/held.png" && work.kind == Some(resources::Subresource::Image) {
        // The signed caller must interrupt a real partial reply. Flush a
        // v2 prefix, never complete it and fail if the supervisor disappears.
        use std::io::Write;
        #[cfg(test)]
        marker::resist_term();
        let mut output = io::stdout().lock();
        output.write_all(b"BR").unwrap();
        output.flush().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(5));
        std::process::exit(1);
    }
    #[cfg(test)]
    faults::run(path);
    let response = if let Some(probe) = probe {
        probe.response(&work, ids)
    } else if let Some(response) = fixtures::fixture(path) {
        response
    } else {
        // Unknown paths have no test peer. Consume the ticket without DNS.
        broker.transport_failed(work.ticket).unwrap();
        return Outcome {
            result: Err(broker::Error::Broker(
                resources::broker::BrokerError::Denied,
            )),
            other_timeouts: vec![],
        };
    };
    let peer = Peer::new(false, true);
    // A fresh unrelated authority exercises the real verifier. Even the
    // correct DNS name must not let this peer receive a GET.
    let root = if path == "/wrong-cert" {
        Peer::new(false, true).root
    } else {
        peer.root.clone()
    };
    let mut memory = Memory {
        peer: Some(peer),
        stride: usize::MAX,
        response,
        ..Memory::default()
    };
    // Inject at the channel boundary so the stall and cancellation tests
    // never depend on real-time sleeps or delayed server responses.
    memory.fault = match path {
        "/cancel.png" => Fault::CancelRead,
        "/stall.png" => Fault::StallTcp,
        "/transport" => Fault::NoProgress,
        _ => Fault::None,
    };
    if let Some(probe) = probe {
        probe.configure(work.ticket, &mut memory);
    }
    let stop = memory.stop.clone();
    let controls = Controls {
        resolver: "192.0.2.1:53".parse().unwrap(),
        ids,
        elapsed: &|| start.elapsed(),
        cancelled: &stop,
    };
    let outcome = broker::drive_fixture(broker, work.ticket, controls, &mut memory, &root);
    assert_eq!(memory.resolver_calls, 1);
    assert_eq!(memory.questions, [1, 28]);
    assert_eq!(memory.query_ids, ids);
    if let Some(probe) = probe {
        probe.verify(&work, &memory, &outcome);
        return outcome;
    }
    let pinned = SocketAddr::from(([93, 184, 216, 34], peer_port));
    assert_eq!(memory.connections, [pinned]);
    assert!(memory.stream_dropped);
    if path == "/cancel.png" {
        assert!(matches!(outcome.result, Err(broker::Error::Cancelled)));
    }
    if matches!(
        path,
        "/cancel.png" | "/stall.png" | "/transport" | "/wrong-cert"
    ) {
        assert!(outcome.result.is_err() && memory.request.is_empty());
    } else {
        verify_get(&memory, &authority, path);
    }
    outcome
}

fn verify_get(memory: &Memory, authority: &str, path: &str) {
    assert_eq!(memory.server_name.as_deref(), Some("fixture.test"));
    // The public rules add the same few fields to every request.
    let request = std::str::from_utf8(&memory.request).unwrap();
    assert!(request.starts_with(&format!("GET {path} HTTP/1.1\r\nHost: {authority}\r\n")));
    assert!(request.ends_with("Connection: close\r\n\r\n"));
    assert!(!request.contains("Cookie") && !request.contains("Referer"));
    // Invalid framing can retire the exchange before the TLS close.
    if path != "/protocol" {
        assert!(memory.closed);
    }
}
