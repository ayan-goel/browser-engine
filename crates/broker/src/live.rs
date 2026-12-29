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
use transport::Exchange;

#[cfg(all(browser_seed, feature = "trial-evidence", trial_evidence))]
compile_error!("Choose one security data source");

#[cfg(any(test, browser_seed))]
mod browser;
mod lookup;
#[cfg(test)]
mod tests;
#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
mod trial;
#[cfg(any(test, browser_seed))]
mod update;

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

/// Drive one public hop. Trust is fixed here and never a parameter. A trial
/// build drops this path, so it cannot load a page outside its scope.
#[cfg(any(
    test,
    not(any(browser_seed, all(feature = "trial-evidence", trial_evidence)))
))]
pub(crate) fn drive(
    broker: &mut Broker,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
) -> Outcome {
    // Judge the clock first. A wrong clock must not even cause a lookup.
    let trust = tls::Moment::check(clocks.wall)
        .map(tls::Trust::Public)
        .map_err(|error| Error::Exchange(transport::Error::Tls(error)));
    drive_with(broker, ticket, clocks, io, trust)
}

fn drive_with(
    broker: &mut Broker,
    ticket: Ticket,
    clocks: Clocks<'_>,
    io: &mut impl PublicIo,
    trust: Result<tls::Trust<'_>, Error>,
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
    let result = trust.and_then(|trust| run(&mut hop, io, trust));
    settle(hop, result)
}

fn run(
    hop: &mut Hop<'_>,
    io: &mut impl PublicIo,
    trust: tls::Trust<'_>,
) -> Result<Completion, Error> {
    let host = hop.broker.unresolved_host(hop.ticket)?.to_owned();
    // Keep a name that leads nowhere apart from a server that is down.
    // Someone can act on the difference, and neither reveals an answer.
    let answers = hop
        .attempt(|wait| io.resolve(&host, wait))
        .map_err(|error| match error {
            Error::Io(kind) => Error::Lookup(kind),
            other => other,
        })?;
    if answers.is_empty() {
        return Err(Error::Lookup(ErrorKind::NotFound));
    }
    let (exchange, hello) = Exchange::from_answers(hop.broker, hop.ticket, &answers, trust)?;
    let peer = exchange.peer();
    let stream = hop.attempt(|wait| io.tcp(peer, wait))?;
    hop.transfer(stream, exchange, &hello)
}

#[cfg(any(
    test,
    not(any(browser_seed, all(feature = "trial-evidence", trial_evidence)))
))]
fn serve(
    ids: [u64; 2],
    input: impl BufRead,
    output: impl Write,
    stopped: &dyn Fn() -> bool,
    wall: fn() -> SystemTime,
    io: &mut impl PublicIo,
) -> Result<(), ipc::Error> {
    serve_with(ids, input, output, stopped, wall, |broker, work, clocks| {
        drive(broker, work.ticket, clocks, io)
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
    #[cfg(browser_seed)]
    let maintenance = args == ["--security", "1", "1"];
    #[cfg(not(browser_seed))]
    let maintenance = false;
    // A maintenance worker has a separate, fixed launch shape. It still
    // installs every ordinary limit before it can claim a socket.
    let ids = if maintenance {
        ipc::guard::install().then_some([1, 1])
    } else {
        admit(&args, ipc::guard::install)
    };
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
    #[cfg(browser_seed)]
    let served = if maintenance {
        let roots = include_bytes!(env!("BROWSER_PUBLISHER_ROOTS"));
        ipc::respond(input, output, |file| {
            update::fetch(file, roots, &stopped, &mut sockets)
        })
    } else {
        let mut input = input;
        let Ok(data) = browser::startup(&mut input) else {
            return ExitCode::FAILURE;
        };
        browser::serve(
            ids,
            input,
            output,
            &stopped,
            SystemTime::now,
            Ok(data),
            &mut sockets,
        )
    };
    #[cfg(not(any(browser_seed, all(feature = "trial-evidence", trial_evidence))))]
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
