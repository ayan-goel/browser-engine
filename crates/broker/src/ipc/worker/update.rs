//! One authenticated child per publisher file. A fresh pipe binds the
//! response to the request. Page frames and URLs have no encoding here.
use super::{Budget, Confirm, Contract, Error, Id, Pipe, Worker, launch};
use std::io::{Read, Write};
use std::path::Path;
use tls::SecurityFile;

const MAX: usize = 4 << 20;
const HEADER: usize = 36;

fn request(file: SecurityFile) -> Result<[u8; HEADER], Error> {
    file.endpoint().map_err(|_| Error::Denied)?;
    let mut bytes = [0; HEADER];
    bytes[..3].copy_from_slice(b"SU\x01");
    bytes[3] = match file {
        SecurityFile::Logs => 1,
        SecurityFile::Schema => 2,
        SecurityFile::Policy => 3,
        SecurityFile::Revocations(pin) => {
            bytes[4..].copy_from_slice(&pin);
            4
        }
    };
    Ok(bytes)
}

#[cfg(any(test, browser_seed))]
pub(crate) fn respond(
    mut input: impl Read,
    mut output: impl Write,
    fetch: impl FnOnce(SecurityFile) -> Result<Vec<u8>, tls::Error>,
) -> Result<(), Error> {
    let mut bytes = [0; HEADER];
    input.read_exact(&mut bytes)?;
    let file = match bytes[3] {
        1 => SecurityFile::Logs,
        2 => SecurityFile::Schema,
        3 => SecurityFile::Policy,
        4 => SecurityFile::Revocations(bytes[4..].try_into().map_err(|_| Error::Malformed)?),
        _ => return Err(Error::Denied),
    };
    if request(file)? != bytes {
        return Err(Error::Malformed);
    }
    // On a failed exchange send a single empty receipt. Never expose
    // partial bytes, redirect targets or network diagnostics.
    let body = fetch(file).unwrap_or_default();
    if body.len() > MAX {
        return Err(Error::Limit);
    }
    output.write_all(&bytes)?;
    output.write_all(&(body.len() as u32).to_be_bytes())?;
    output.write_all(&body)?;
    output.flush()?;
    Ok(())
}

fn receive(mut input: impl Read, expected: [u8; HEADER]) -> Result<Vec<u8>, Error> {
    let mut echo = [0; HEADER];
    input.read_exact(&mut echo)?;
    if echo != expected {
        return Err(Error::Malformed);
    }
    let mut size = [0; 4];
    input.read_exact(&mut size)?;
    let size = u32::from_be_bytes(size) as usize;
    if size > MAX {
        return Err(Error::Limit);
    }
    let mut data = vec![0; size];
    input.read_exact(&mut data)?;
    if input.read(&mut [0])? != 0 {
        return Err(Error::Malformed);
    }
    if size == 0 {
        return Err(Error::Transport);
    }
    Ok(data)
}

/// Called only by the broker service while holding its refresh lock.
/// This path has no unconfirmed or unsigned launch mode.
pub(crate) fn retrieve(
    tool: &Path,
    confirm: Confirm,
    file: SecurityFile,
    budget: &mut Budget<'_>,
) -> Result<Vec<u8>, Error> {
    let header = request(file)?;
    if !tool.is_absolute() {
        return Err(Error::Denied);
    }
    budget.check()?;
    let id = Id::first(Contract::Public, 1, 1)?;
    let child = launch::maintenance(tool, id)?;
    let mut worker = Worker {
        id,
        child,
        remaining: MAX,
    };
    let result = worker.admit(confirm, budget).and_then(|_| {
        if !worker.child.process.intact() {
            return Err(Error::Untrusted);
        }
        Pipe {
            end: &mut worker.child.input,
            received: false,
            budget,
        }
        .write_all(&header)?;
        let bytes = receive(
            Pipe {
                end: &mut worker.child.output,
                received: false,
                budget,
            },
            header,
        )?;
        if !worker.child.process.intact() {
            return Err(Error::Untrusted);
        }
        Ok(bytes)
    });
    // Keep the pipe ends alive until wait4 confirms this exact child.
    // A forced stop may release resources but never authenticates a file.
    let process = &mut worker.child.process;
    if let Err(failure) = process.terminate() {
        return Err(Error::Cleanup {
            operation: result.err().map(Box::new),
            failure,
        });
    }
    // A simultaneous cancellation cannot turn a lost identity into an
    // ordinary Stop. The service must close the pool on that outcome.
    if matches!(result, Err(Error::Untrusted)) {
        return result;
    }
    let data = budget.accept(result)?;
    if !process.terminal().is_some_and(|t| t.status.success()) {
        return Err(Error::Untrusted);
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_file_and_no_page_messages() {
        let sent = request(SecurityFile::Schema).unwrap();
        let mut reply = vec![];
        respond(&sent[..], &mut reply, |file| {
            assert_eq!(file, SecurityFile::Schema);
            Ok(b"body".to_vec())
        })
        .unwrap();
        assert_eq!(receive(&reply[..], sent).unwrap(), b"body");
        assert!(receive(&reply[..], request(SecurityFile::Policy).unwrap()).is_err());
        for i in 0..reply.len() {
            assert!(receive(&reply[..i], sent).is_err());
        }
        reply.push(0);
        assert!(receive(&reply[..], sent).is_err());
        reply[HEADER..HEADER + 4].fill(255);
        assert_eq!(receive(&reply[..], sent), Err(Error::Limit));
        for i in [0, 1, 2, 3, 4, 35] {
            let mut changed = sent;
            changed[i] ^= 128;
            assert!(respond(&changed[..], vec![], |_| panic!("unexpected download")).is_err());
        }
        assert!(request(SecurityFile::Revocations([0; 32])).is_err());
    }

    #[test]
    fn failure_releases_no_data() {
        let sent = request(SecurityFile::Logs).unwrap();
        let mut reply = vec![];
        respond(&sent[..], &mut reply, |_| Err(tls::Error::Closed)).unwrap();
        assert_eq!(receive(&reply[..], sent), Err(Error::Transport));
    }
}
