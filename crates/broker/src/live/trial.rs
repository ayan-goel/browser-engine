//! The one page a trial child may load (ADR 240). Compiled into unit tests
//! and a build with both trial switches. An ordinary child has none of it.
use super::{PublicIo, drive_with, serve_with};
use crate::{Error, ipc};
use resources::broker::{BrokerError, Dispatch};
use resources::{Subresource, Url};
use std::cell::Cell;
use std::io::{BufRead, Write};
use std::time::SystemTime;
use tls::Trust;

/// One exact document address. It widens nothing: the public contract, the
/// scheduler and the socket authority still apply their own rules.
pub(super) struct Scope {
    page: Url,
    attempted: Cell<bool>,
}

impl Scope {
    /// Requires the canonical spelling, so the address a person approved is
    /// the address compared, with no query that could carry an action.
    pub fn new(host: &str, path: &str) -> Option<Self> {
        let text = format!("https://{host}{path}");
        let page = Url::parse(&text).ok()?;
        let exact = page.as_str() == text
            && page.origin().host() == host
            && page.request_target() == path
            && !path.contains(['?', '#']);
        exact.then_some(Self {
            page,
            attempted: Cell::new(false),
        })
    }

    fn permits(&self, kind: Option<Subresource>, url: &Url) -> bool {
        match kind {
            None => url.as_str() == self.page.as_str(),
            Some(Subresource::Style | Subresource::Image) => url.origin() == self.page.origin(),
            // The one-page trial is static.
            Some(_) => false,
        }
    }

    /// INVARIANT: The driver calls this for every hop before it looks up a
    /// name. A refused address is never sent to a resolver, and `evidence`
    /// runs only for an address that may be loaded.
    pub fn admit<'a>(
        &self,
        work: &Dispatch,
        evidence: impl FnOnce() -> Result<Trust<'a>, tls::Error>,
    ) -> Result<Trust<'a>, Error> {
        // Spend the only document before evidence or DNS. Even a redirect
        // to the identical URL would otherwise start a second document GET.
        if (work.kind.is_none() && self.attempted.replace(true))
            || !self.permits(work.kind, &work.url)
        {
            return Err(Error::Broker(BrokerError::Forbidden));
        }
        evidence().map_err(|error| Error::Exchange(transport::Error::Tls(error)))
    }
}

/// Each hop passes `admit` before the ordinary driver can look up a name.
pub(super) fn serve<'a>(
    ids: [u64; 2],
    input: impl BufRead,
    output: impl Write,
    stopped: &dyn Fn() -> bool,
    wall: fn() -> SystemTime,
    admit: impl Fn(&Dispatch) -> Result<Trust<'a>, Error>,
    io: &mut impl PublicIo,
) -> Result<(), ipc::Error> {
    serve_with(ids, input, output, stopped, wall, |broker, work, clocks| {
        // The bundle reads its own clock. Keep the ordinary child's rule on
        // the driver's sample too, so neither one alone can pass.
        let trust = tls::Moment::check(clocks.wall)
            .map_err(|error| Error::Exchange(transport::Error::Tls(error)))
            .and_then(|_| admit(&work));
        drive_with(broker, work.ticket, clocks, io, trust, None)
    })
}

/// The compiled bundle fixes the page too, so an address can never be
/// approved separately from the evidence that covers it.
#[cfg(all(feature = "trial-evidence", trial_evidence))]
pub(super) fn open() -> Option<impl Fn(&Dispatch) -> Result<Trust<'static>, Error>> {
    let trial = tls::Trial::open(SystemTime::now).ok()?;
    let scope = Scope::new(trial.host(), trial.path())?;
    Some(move |work: &Dispatch| {
        scope.admit(work, || {
            trial.check()?;
            Ok(Trust::Trial(trial.clone()))
        })
    })
}
