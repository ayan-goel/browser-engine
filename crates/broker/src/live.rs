//! The production child: public HTTPS GET through the system resolver, real
//! sockets and the reviewed Mozilla roots. Compiled into unit tests and the
//! network-broker executable only. ADR 093 lists what activation still needs.
use crate::driver::Hop;
use crate::ipc::{self, Rules};
use crate::sockets::{Authority, Sockets, poll};
use crate::{Channel, Error, Outcome, settle};
use resources::Delivery;
use resources::broker::{Broker, Completion, Intent, Ticket};
use std::io::{self, BufRead, Write};
use std::net::{IpAddr, SocketAddr};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};
use transport::Exchange;

mod lookup;
#[cfg(test)]
mod tests;

/// Printed on a refused launch. The build guard searches finished artifacts
/// for these bytes, so keep them reachable from `main`.
const MARK: &str = "browser-engine network child";

/// Everything a public hop asks of the outside world.
pub(crate) trait PublicIo {
    /// Return every address of both families, or an error.
    fn resolve(&mut self, host: &str, wait: Duration) -> io::Result<Vec<IpAddr>>;
    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_>;
}

impl PublicIo for Sockets<'_> {
    fn resolve(&mut self, host: &str, wait: Duration) -> io::Result<Vec<IpAddr>> {
        lookup::system(host, wait, self.stopped())
    }

    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        self.connect(pinned, wait)
    }
}

pub(crate) struct Clocks<'a> {
    pub wall: SystemTime,
    pub elapsed: &'a dyn Fn() -> Duration,
    pub cancelled: &'a AtomicBool,
}

/// Drive one public hop. Trust is fixed here and never a parameter.
pub(crate) fn drive(
    broker: &mut Broker,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
) -> Outcome {
    // Judge the clock first. A wrong clock must not even cause a lookup.
    let trust = tls::Moment::check(clocks.wall).map(tls::Trust::Public);
    drive_with(broker, ticket, clocks, io, trust)
}

fn drive_with(
    broker: &mut Broker,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
    trust: Result<tls::Trust<'_>, tls::Error>,
) -> Outcome {
    let mut hop = Hop {
        broker,
        ticket,
        elapsed: clocks.elapsed,
        cancelled: clocks.cancelled,
        // S03 allows 10 s to headers. The controlled one-second wait would
        // fail ordinary slow servers, so wait up to the hop's own deadline.
        wait: Broker::remaining,
        other_timeouts: Vec::new(),
    };
    let result = trust
        .map_err(|error| Error::Exchange(transport::Error::Tls(error)))
        .and_then(|trust| run(&mut hop, io, trust));
    settle(hop, result)
}

fn run(
    hop: &mut Hop<'_>,
    io: &mut impl PublicIo,
    trust: tls::Trust<'_>,
) -> Result<Completion, Error> {
    let host = hop.broker.unresolved_host(hop.ticket)?.to_owned();
    let answers = hop.attempt(|wait| io.resolve(&host, wait))?;
    let (exchange, hello) = Exchange::from_answers(hop.broker, hop.ticket, &answers, trust)?;
    let peer = exchange.peer();
    let stream = hop.attempt(|wait| io.tcp(peer, wait))?;
    hop.transfer(stream, exchange, &hello)
}

// Queries belong to public addresses. A fragment is still the caller's and
// has no reason to reach a process that talks to the network.
const PUBLIC: Rules = Rules {
    intent: Intent::Live,
    broker: Broker::public,
    admits: Delivery::permits_public,
    refused: &['#'],
};

fn serve(
    [tab, document]: [u64; 2],
    input: impl BufRead,
    output: impl Write,
    stopped: &dyn Fn() -> bool,
    wall: fn() -> SystemTime,
    io: &mut impl PublicIo,
) -> Result<(), ipc::Error> {
    ipc::serve_with(
        &PUBLIC,
        tab,
        document,
        input,
        output,
        |broker, work, start| {
            let cancelled = AtomicBool::new(false);
            let elapsed = || {
                // The driver reads this clock around every operation and then
                // checks the flag. Notice a vanished owner at the same points.
                cancelled.store(stopped(), Ordering::Relaxed);
                start.elapsed()
            };
            let clocks = Clocks {
                wall: wall(),
                elapsed: &elapsed,
                cancelled: &cancelled,
            };
            drive(broker, work.ticket, clocks, io)
        },
    )
}

/// Entry point of the network-broker executable. The owner passes identities
/// on the command line and everything else over the private pipes.
pub fn main(args: impl Iterator<Item = String>) -> ExitCode {
    let args: Vec<_> = args.collect();
    let ids = match args.as_slice() {
        [mode, tab, document] if mode == "--child" => tab
            .parse()
            .ok()
            .zip(document.parse().ok())
            .map(<[u64; 2]>::from),
        _ => None,
    };
    // Claim the authority only for a launch that names its document.
    let Some((ids, authority)) = ids.and_then(|ids| Authority::claim().map(|a| (ids, a))) else {
        eprintln!("{MARK}: start this only from the broker service");
        return ExitCode::FAILURE;
    };
    let stdin = io::stdin();
    let stopped = || poll::hung_up(&stdin);
    let mut sockets = Sockets::new(authority, &stopped);
    let served = serve(
        ids,
        stdin.lock(),
        io::stdout().lock(),
        &stopped,
        SystemTime::now,
        &mut sockets,
    );
    if served.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
