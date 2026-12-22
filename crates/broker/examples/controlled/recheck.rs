use super::{Fault, Memory};
use broker::{Error, Outcome};
use resources::broker::{BrokerError, Completion, Dispatch, Ticket};
use resources::{RequestError, UrlError, dns};
use std::net::Ipv6Addr;

enum Scenario {
    Valid,
    Mixed,
    Mismatch,
}

pub(super) struct Recheck {
    first: Ticket,
    scenario: Scenario,
}

impl Recheck {
    // Choose the case once per document. All three redirects land on the
    // same URL without adding control fields to the broker protocol.
    pub(super) fn start(work: &Dispatch) -> Option<Self> {
        let scenario = match work.url.request_target() {
            "/recheck/valid" => Scenario::Valid,
            "/recheck/mixed" => Scenario::Mixed,
            "/recheck/mismatch" => Scenario::Mismatch,
            _ => return None,
        };
        Some(Self {
            first: work.ticket,
            scenario,
        })
    }

    pub(super) fn response(&self, work: &Dispatch, ids: [u16; 2]) -> Vec<u8> {
        assert_eq!(work.ticket.request(), self.first.request());
        if work.ticket == self.first {
            assert_eq!(ids, [1, 2]);
            return super::fixtures::redirect("/color.html");
        }
        // A third dispatch or a replay of the first ticket fails before
        // it can create a replacement peer.
        assert_eq!(ids, [3, 4]);
        assert_eq!(work.url.as_str(), "https://fixture.test/color.html");
        super::fixtures::fixture("/color.html").unwrap()
    }

    pub(super) fn configure(&self, ticket: Ticket, memory: &mut Memory) {
        if ticket == self.first {
            return;
        }
        memory.v4 = Some([93, 184, 216, 35]);
        let v6 = match self.scenario {
            Scenario::Mixed => Ipv6Addr::LOCALHOST,
            Scenario::Valid | Scenario::Mismatch => "2606:2800:220:1::35".parse().unwrap(),
        };
        memory.v6 = v6.octets().to_vec();
        if matches!(self.scenario, Scenario::Mismatch) {
            // The memory stream reports the first peer at the same port.
            memory.fault = Fault::WrongPeer;
        }
    }

    pub(super) fn verify(&self, work: &Dispatch, memory: &Memory, outcome: &Outcome) {
        if work.ticket == self.first {
            assert!(matches!(&outcome.result, Ok(Completion::Redirect(url))
                if url.as_str() == "https://fixture.test/color.html"));
            assert_eq!(memory.connections, ["93.184.216.34:443".parse().unwrap()]);
            assert!(memory.stream_dropped);
            super::verify_get(memory, "fixture.test", work.url.request_target());
            return;
        }
        // Both refusals map to Policy over IPC. Require the precise cause
        // and observed channel traffic before allowing that reply.
        if matches!(self.scenario, Scenario::Mixed) {
            let denied = RequestError::Url(UrlError::ForbiddenAddress);
            let error = BrokerError::Dns(dns::Error::Request(denied));
            assert_eq!(outcome.result.as_ref().unwrap_err(), &Error::Broker(error));
            assert!(memory.connections.is_empty());
            assert!(memory.peer.is_some());
        } else {
            assert_eq!(memory.connections, ["93.184.216.35:443".parse().unwrap()]);
            assert!(memory.stream_dropped);
            if matches!(self.scenario, Scenario::Valid) {
                super::verify_get(memory, "fixture.test", "/color.html");
                return;
            }
            assert_eq!(outcome.result.as_ref().unwrap_err(), &Error::PeerMismatch);
        }
        assert_eq!(memory.writes, 0);
        assert!(memory.server_name.is_none());
        assert!(memory.request.is_empty());
    }
}
