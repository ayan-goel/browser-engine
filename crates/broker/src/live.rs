//! The production child: public HTTPS GET through the system resolver, real
//! sockets and the reviewed Mozilla roots. Compiled into unit tests and the
//! network-broker executable only. ADR 093 lists what activation still needs.
use crate::driver::Hop;
use crate::ipc;
use crate::sockets::{Authority, Sockets, poll};
use crate::{Channel, Error, Outcome, settle};
use resources::broker::{Broker, Completion, Dispatch, Ticket};
use std::io::{self, BufRead, ErrorKind, Write};
use std::net::{IpAddr, SocketAddr};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};
use transport::{Exchange, Idle};

#[cfg(browser_seed)]
compile_error!("Legacy startup data is no longer a worker mode");

#[cfg(all(browser_system, any(trial_evidence, not(network_child))))]
compile_error!("The system evaluator belongs only to the standalone network worker");

#[cfg(test)]
mod browser;
mod lookup;
#[cfg(browser_system)]
mod system;
#[cfg(test)]
mod tests;
#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
mod trial;
#[cfg(test)]
mod update;

/// Printed on a refused launch. The build guard searches finished artifacts
/// for these bytes, so keep them reachable from `main`.
const MARK: &str = "browser-engine network child";

/// Everything a public hop asks of the outside world.
pub(crate) trait PublicIo {
    /// Return every address of both families, or an error.
    fn resolve(&mut self, host: &str, wait: Duration) -> io::Result<Vec<IpAddr>>;
    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_>;

    /// Take back the connection that `Channel::park` numbered. An adapter
    /// that keeps nothing has none.
    fn reopen(&mut self, _id: u64) -> io::Result<impl Channel + '_> {
        Err::<Closed, _>(ErrorKind::NotConnected.into())
    }
}

/// No connection. This type has no value, so nothing can use it as one.
pub(crate) enum Closed {}

impl Channel for Closed {
    fn peer_addr(&self) -> io::Result<SocketAddr> {
        match *self {}
    }
    fn send(&mut self, _: &[u8], _: Duration) -> io::Result<usize> {
        match *self {}
    }
    fn receive(&mut self, _: &mut [u8], _: Duration) -> io::Result<(usize, SocketAddr)> {
        match *self {}
    }
}

/// Connections that this page's child keeps between its requests. They end
/// with the child, so no page, tab or later visit can share one.
#[derive(Default)]
pub(crate) struct Kept(Vec<(Idle, u64)>);

impl PublicIo for Sockets<'_> {
    fn resolve(&mut self, host: &str, wait: Duration) -> io::Result<Vec<IpAddr>> {
        lookup::system(host, wait, self.stopped())
    }

    fn tcp(&mut self, pinned: SocketAddr, wait: Duration) -> io::Result<impl Channel + '_> {
        self.connect(pinned, wait)
    }

    fn reopen(&mut self, id: u64) -> io::Result<impl Channel + '_> {
        Sockets::reopen(self, id)
    }
}

pub(crate) struct Clocks<'a> {
    pub wall: SystemTime,
    pub elapsed: &'a dyn Fn() -> Duration,
    pub cancelled: &'a AtomicBool,
}

/// Drive one public hop. Trust is fixed here and never a parameter. A trial
/// build drops this path, so it cannot load a page outside its scope.
#[cfg(any(test, not(all(feature = "trial-evidence", trial_evidence))))]
pub(crate) fn drive(
    broker: &mut Broker,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
    kept: Option<&mut Kept>,
) -> Outcome {
    // Judge the clock first. A wrong clock must not even cause a lookup.
    let trust = tls::Moment::check(clocks.wall)
        .map(|at| {
            // No runtime selector: only the independently linked Mac worker
            // can use the system evaluator. Offline builds still fail closed.
            #[cfg(browser_system)]
            {
                tls::Trust::System(at, system::evaluate)
            }
            #[cfg(not(browser_system))]
            {
                tls::Trust::Public(at)
            }
        })
        .map_err(|error| Error::Exchange(transport::Error::Tls(error)));
    drive_with(broker, ticket, clocks, io, trust, kept)
}

fn drive_with(
    broker: &mut Broker,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
    trust: Result<tls::Trust<'_>, Error>,
    kept: Option<&mut Kept>,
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
    let result = trust.and_then(|trust| run(&mut hop, io, trust, kept));
    settle(hop, result)
}

/// Without `kept`, a hop asks the server to close and keeps nothing.
fn run(
    hop: &mut Hop<'_>,
    io: &mut impl PublicIo,
    trust: tls::Trust<'_>,
    mut kept: Option<&mut Kept>,
) -> Result<Completion, Error> {
    let origin = hop.broker.unresolved_origin(hop.ticket)?.clone();
    if let Some(kept) = &mut kept
        && let Some(at) = kept.0.iter().position(|(idle, _)| idle.serves(&origin))
    {
        let (idle, id) = kept.0.remove(at);
        match again(hop, io, idle, id) {
            Err(Error::Exchange(transport::Error::Stale)) => hop.broker.unpin(hop.ticket)?,
            Err(error) => return Err(error),
            Ok((completion, next)) => {
                kept.0.extend(next);
                return Ok(completion);
            }
        }
    }
    // Keep a name that leads nowhere apart from a server that is down.
    // Someone can act on the difference, and neither reveals an answer.
    let answers = hop
        .attempt(|wait| io.resolve(origin.host(), wait))
        .map_err(|error| match error {
            Error::Io(kind) => Error::Lookup(kind),
            other => other,
        })?;
    if answers.is_empty() {
        return Err(Error::Lookup(ErrorKind::NotFound));
    }
    let (mut exchange, hello) = Exchange::from_answers(hop.broker, hop.ticket, &answers, trust)?;
    if kept.is_some() {
        exchange = exchange.keep();
    }
    let peer = exchange.peer();
    let stream = hop.attempt(|wait| io.tcp(peer, wait))?;
    let (completion, next) = hop.converse(stream, exchange, &hello)?;
    if let Some(kept) = kept {
        kept.0.extend(next);
    }
    Ok(completion)
}

/// Ask over a kept connection.
fn again(
    hop: &mut Hop<'_>,
    io: &mut impl PublicIo,
    idle: Idle,
    id: u64,
) -> Result<(Completion, Option<(Idle, u64)>), Error> {
    let (exchange, request) = Exchange::resume(hop.broker, hop.ticket, idle)?;
    let stream = hop
        .attempt(|_| io.reopen(id))
        .map_err(|error| match error {
            // The adapter closed its oldest connection to make room.
            Error::Io(ErrorKind::NotConnected) => Error::Exchange(transport::Error::Stale),
            other => other,
        })?;
    hop.converse(stream, exchange, &request)
}

#[cfg(any(test, not(all(feature = "trial-evidence", trial_evidence))))]
fn serve(
    ids: [u64; 2],
    input: impl BufRead,
    output: impl Write,
    stopped: &dyn Fn() -> bool,
    wall: fn() -> SystemTime,
    io: &mut impl PublicIo,
) -> Result<(), ipc::Error> {
    let mut kept = Kept::default();
    serve_with(ids, input, output, stopped, wall, |broker, work, clocks| {
        drive(broker, work.ticket, clocks, io, Some(&mut kept))
    })
}

fn serve_with(
    [tab, document]: [u64; 2],
    input: impl BufRead,
    output: impl Write,
    stopped: &dyn Fn() -> bool,
    wall: fn() -> SystemTime,
    mut hop: impl FnMut(&mut Broker, Dispatch, Clocks<'_>) -> Outcome,
) -> Result<(), ipc::Error> {
    ipc::serve_public(tab, document, input, output, |broker, work, start| {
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
        hop(broker, work, clocks)
    })
}

/// The tab and document of an exact launch by the broker service.
///
/// INVARIANT: The worker limits of ADR 236 are in force before anything can
/// claim sockets, open evidence or read a request. The compiled-reply child
/// installs the same ones, so the owner accounts for both alike.
fn admit(args: &[String], limit: impl FnOnce() -> bool) -> Option<[u64; 2]> {
    let [mode, tab, document] = args else {
        return None;
    };
    let ids = [tab.parse().ok()?, document.parse().ok()?];
    (mode == "--child" && limit()).then_some(ids)
}

/// Entry point of the network-broker executable. The owner passes identities
/// on the command line and everything else over the private pipes.
pub fn main(args: impl Iterator<Item = String>) -> ExitCode {
    let args: Vec<_> = args.collect();
    let ids = admit(&args, ipc::guard::install);
    let Some(ids) = ids else {
        eprintln!("{MARK}: start this only from the broker service");
        return ExitCode::FAILURE;
    };
    // Open the bundle before claiming sockets. A trial child without fresh,
    // reviewed evidence ends here and can reach nothing.
    #[cfg(all(feature = "trial-evidence", trial_evidence))]
    let Some(admit) = trial::open() else {
        eprintln!("{MARK}: no reviewed evidence");
        return ExitCode::FAILURE;
    };
    // Claim the authority only for a launch that names its document.
    let Some(authority) = Authority::claim() else {
        eprintln!("{MARK}: start this only from the broker service");
        return ExitCode::FAILURE;
    };
    let stdin = io::stdin();
    let stopped = || poll::hung_up(&stdin);
    let mut sockets = Sockets::new(authority, &stopped);
    let (input, output) = (stdin.lock(), io::stdout().lock());
    #[cfg(not(all(feature = "trial-evidence", trial_evidence)))]
    let served = serve(ids, input, output, &stopped, SystemTime::now, &mut sockets);
    #[cfg(all(feature = "trial-evidence", trial_evidence))]
    let served = trial::serve(
        ids,
        input,
        output,
        &stopped,
        SystemTime::now,
        admit,
        &mut sockets,
    );
    if served.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
