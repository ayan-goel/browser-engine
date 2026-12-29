//! A fresh worker owns one document. The service's private record must
//! match the worker's embedded authorities before any page request.
use super::{Error, PublicIo, drive_with, ipc, serve_with};
use std::io::{BufRead, Write};
use std::time::SystemTime;
use tls::{BrowserTrust, Moment, Trust};

#[cfg(browser_seed)]
pub(super) fn startup(input: &mut impl BufRead) -> Result<BrowserTrust, ipc::Error> {
    // Never accept a new set of authorities from the service. Even an
    // updated record must match the child’s own signed installation.
    let installed = include_bytes!(env!("BROWSER_SECURITY_DATA"));
    let bytes = ipc::read(input)?;
    tls::SecurityState::restore(installed, &bytes)
        .and_then(|state| state.trust())
        .map_err(|_| ipc::Error::Certificate)
}

pub(super) fn serve(
    ids: [u64; 2],
    input: impl BufRead,
    output: impl Write,
    stopped: &dyn Fn() -> bool,
    wall: fn() -> SystemTime,
    data: Result<BrowserTrust, tls::Error>,
    io: &mut impl PublicIo,
) -> Result<(), ipc::Error> {
    serve_with(ids, input, output, stopped, wall, |broker, work, clocks| {
        // Fail as a certificate error without sending DNS traffic, even if
        // data expired after the document and before a redirect or image.
        let trust = Moment::check(clocks.wall)
            .and_then(|_| data.clone().map_err(|_| tls::Error::Certificate))
            .and_then(|snapshot| {
                snapshot.check()?;
                Ok(Trust::Browser(snapshot))
            })
            .map_err(|error| Error::Exchange(transport::Error::Tls(error)));
        drive_with(broker, work.ticket, clocks, io, trust)
    })
}
