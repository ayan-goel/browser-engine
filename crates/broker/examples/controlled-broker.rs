//! Test executable only. Never package this reference server with the reader.
#![forbid(unsafe_code)]

#[path = "controlled/checks.rs"]
mod checks;
#[path = "../tests/support/mod.rs"]
#[expect(
    dead_code,
    reason = "The shared driver harness also defines independent fault cases."
)]
mod support;

use broker::{Controls, Outcome, ipc};
use resources::broker::{Broker, Dispatch};
use std::io;
use std::process::ExitCode;
use std::time::Instant;
use support::{Fault, Memory, Peer};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    // Cargo forwards test filters to harness-free examples. Run the whole
    // self-check in that case and keep child launch syntax exact.
    if args.is_empty() || (cfg!(test) && args[0] != "--child") {
        checks::run();
        return ExitCode::SUCCESS;
    }
    if let [mode, tab, document] = args.as_slice() {
        if mode == "--child" {
            // Each hop gets a separate pair on an exclusive memory channel.
            // At most 65 requests with six hops each fit well within u16.
            let mut next = 0u16;
            let result = ipc::serve(
                tab.parse().unwrap_or(0),
                document.parse().unwrap_or(0),
                io::stdin().lock(),
                io::stdout().lock(),
                |broker, work, start| {
                    next += 2;
                    deliver(broker, work, start, [next - 1, next])
                },
            );
            if result.is_ok() {
                return ExitCode::SUCCESS;
            }
        }
    }
    ExitCode::FAILURE
}

fn deliver(broker: &mut Broker, work: Dispatch, start: &Instant, ids: [u16; 2]) -> Outcome {
    let path = work.url.request_target();
    let Some(response) = fixture(path) else {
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
    let root = peer.root.clone();
    let mut memory = Memory {
        peer: Some(peer),
        stride: usize::MAX,
        response,
        ..Memory::default()
    };
    if path == "/cancel.png" {
        // Inject cancellation during the first TLS read without a timing race.
        memory.fault = Fault::CancelRead;
    }
    let stop = memory.stop.clone();
    let controls = Controls {
        resolver: "192.0.2.1:53".parse().unwrap(),
        ids,
        root_der: &root,
        elapsed: &|| start.elapsed(),
        cancelled: &stop,
    };
    let outcome = broker::drive(broker, work.ticket, controls, &mut memory);
    assert_eq!(memory.questions, [1, 28]);
    assert_eq!(memory.connections, ["93.184.216.34:443".parse().unwrap()]);
    if path == "/cancel.png" {
        assert!(matches!(outcome.result, Err(broker::Error::Cancelled)));
        assert!(memory.request.is_empty() && memory.stream_dropped);
    } else {
        let expected = format!(
            "GET {path} HTTP/1.1\r\nHost: fixture.test\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n"
        );
        assert!(memory.request == expected.as_bytes());
        assert!(memory.closed && memory.stream_dropped);
    }
    outcome
}

fn fixture(path: &str) -> Option<Vec<u8>> {
    let (media, bytes): (&str, &[u8]) = match path {
        "/old/start" => {
            return Some(
                b"HTTP/1.1 302 Found\r\nLocation: /color.html\r\nContent-Length: 0\r\n\r\n"
                    .to_vec(),
            );
        }
        "/color.html" => (
            "text/html",
            include_bytes!("../../../tests/fixtures/color.html"),
        ),
        "/color.css" => (
            "text/css",
            include_bytes!("../../../tests/fixtures/color.css"),
        ),
        "/pattern.png" => (
            "image/png",
            include_bytes!("../../../tests/fixtures/pattern.png"),
        ),
        "/pattern.gif" => (
            "image/gif",
            include_bytes!("../../../tests/fixtures/pattern.gif"),
        ),
        "/pattern.jpg" => (
            "image/jpeg",
            include_bytes!("../../../tests/fixtures/pattern.jpg"),
        ),
        "/absent.png" | "/cancel.png" => {
            return Some(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n".to_vec());
        }
        _ => return None,
    };
    let mut response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {media}\r\nContent-Length: {}\r\n\r\n",
        bytes.len()
    )
    .into_bytes();
    response.extend_from_slice(bytes);
    Some(response)
}
