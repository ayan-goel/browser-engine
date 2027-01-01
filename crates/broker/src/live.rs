//! The production child: public HTTPS GET through the system resolver, real
//! sockets and the reviewed Mozilla roots. Compiled into unit tests and the
//! network-broker executable only. ADR 093 lists what activation still needs.
use crate::driver::{Books, Hop};
use crate::ipc;
use crate::sockets::{Authority, Sockets, Stop, poll};
use crate::{Channel, Error, Outcome, settle};
use resources::broker::{Broker, Completion, Ticket};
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
mod keep;
mod lookup;
#[cfg(browser_system)]
mod system;
#[cfg(test)]
mod tests;
#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
mod trial;
#[cfg(test)]
mod update;

use keep::{Closed, Kept, Lend};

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

pub(crate) struct Clocks<'a> {
    pub wall: SystemTime,
    pub elapsed: &'a dyn Fn() -> Duration,
    pub cancelled: &'a AtomicBool,
}

/// Drive one public hop. Trust is fixed here and never a parameter. A trial
/// build drops this path, so it cannot load a page outside its scope.
#[cfg(any(test, not(all(feature = "trial-evidence", trial_evidence))))]
pub(crate) fn drive(
    broker: impl Books,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
    kept: Option<&Kept>,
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
    broker: impl Books,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
    trust: Result<tls::Trust<'_>, Error>,
    kept: Option<&Kept>,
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
fn run<B: Books>(
    hop: &mut Hop<'_, B>,
    io: &mut impl PublicIo,
    trust: tls::Trust<'_>,
    kept: Option<&Kept>,
) -> Result<Completion, Error> {
    let ticket = hop.ticket;
    let origin = hop
        .broker
        .with(|broker| broker.unresolved_origin(ticket).cloned())?;
    if let Some((kept, (idle, id))) = kept.and_then(|kept| Some((kept, kept.take(&origin)?))) {
        match again(hop, io, idle, id) {
            Err(Error::Exchange(transport::Error::Stale)) => {
                hop.broker.with(|broker| broker.unpin(ticket))?;
            }
            Err(error) => return Err(error),
            Ok((completion, next)) => {
                kept.put(next);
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
    let (mut exchange, hello) = hop
        .broker
        .with(|broker| Exchange::from_answers(broker, ticket, &answers, trust))?;
    if kept.is_some() {
        exchange = exchange.keep();
    }
    let peer = exchange.peer();
    let stream = hop.attempt(|wait| io.tcp(peer, wait))?;
    let (completion, next) = hop.converse(stream, exchange, &hello)?;
    if let Some(kept) = kept {
        kept.put(next);
    }
    Ok(completion)
}

/// Ask over a kept connection.
fn again<B: Books>(
    hop: &mut Hop<'_, B>,
    io: &mut impl PublicIo,
    idle: Idle,
    id: u64,
) -> Result<(Completion, Option<(Idle, u64)>), Error> {
    let ticket = hop.ticket;
    let (exchange, request) = hop
        .broker
        .with(|broker| Exchange::resume(broker, ticket, idle))?;
    let stream = hop
        .attempt(|_| io.reopen(id))
        .map_err(|error| match error {
            // The adapter closed its oldest connection to make room.
            Error::Io(ErrorKind::NotConnected) => Error::Exchange(transport::Error::Stale),
            other => other,
        })?;
    hop.converse(stream, exchange, &request)
}

/// The ordinary child. Several parts of its page load at once, each on a
/// thread of its own with a loan of the same sockets.
#[cfg(any(test, not(all(feature = "trial-evidence", trial_evidence))))]
fn serve(
    [tab, document]: [u64; 2],
    input: impl BufRead,
    output: impl Write,
    stopped: &Stop<'_>,
    wall: fn() -> SystemTime,
    sockets: &impl Lend,
) -> Result<(), ipc::Error> {
    let kept = Kept::default();
    ipc::serve_ahead(tab, document, input, output, |desk, work, start| {
        // A transfer that began early has nobody to answer once the page is
        // complete or its owner is gone.
        let over = || stopped() || desk.over();
        let cancelled = AtomicBool::new(false);
        let elapsed = || {
            cancelled.store(over(), Ordering::Relaxed);
            start.elapsed()
        };
        let clocks = Clocks {
            wall: wall(),
            elapsed: &elapsed,
            cancelled: &cancelled,
        };
        drive(
            desk,
            work.ticket,
            clocks,
            &mut sockets.lend(&over),
            Some(&kept),
        )
    })
}

#[cfg(any(test, feature = "trial-evidence"))]
fn serve_with(
    [tab, document]: [u64; 2],
    input: impl BufRead,
    output: impl Write,
    stopped: &dyn Fn() -> bool,
    wall: fn() -> SystemTime,
    mut hop: impl FnMut(&mut Broker, resources::broker::Dispatch, Clocks<'_>) -> Outcome,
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
    #[cfg_attr(not(trial_evidence), expect(unused_mut))]
    let mut sockets = Sockets::new(authority, &stopped);
    let (input, output) = (stdin.lock(), io::stdout().lock());
    #[cfg(not(all(feature = "trial-evidence", trial_evidence)))]
    let served = serve(ids, input, output, &stopped, SystemTime::now, &sockets);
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
