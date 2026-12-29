//! Private issuer data owned by the sandboxed broker service. Never read
//! a storage path from a navigation, worker message or renderer.
use std::fs::{self, DirBuilder, File, Metadata, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tls::{BrowserTrust, SecurityFile, SecurityState};
mod source;
pub(crate) use source::Source;

struct Current {
    trust: BrowserTrust,
    record: Arc<[u8]>,
}

#[cfg(test)]
mod tests;

const DIRECTORY: &str = "BrowserSecurity";
const RECORD: &str = "issuers";
// 16 MiB of lists, 4 MiB of logs, up to 128 issuer certificates and metadata.
const MAX_RECORD: u64 = 29 << 20;

struct Store {
    root: PathBuf,
    directory: File,
    created: bool,
}

#[allow(unsafe_code)]
fn owned(info: &Metadata, mode: u32) -> bool {
    // SAFETY: geteuid takes no arguments and reads only our process identity.
    info.uid() == unsafe { libc::geteuid() } && info.mode() & 0o7777 == mode
}

#[allow(unsafe_code)]
fn exclusive(directory: &File) -> io::Result<()> {
    // SAFETY: The descriptor remains open throughout this nonblocking call.
    // Lock the directory so replacement cannot invalidate the reservation.
    if unsafe { libc::flock(directory.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

impl Store {
    fn open(parent: &Path) -> io::Result<Self> {
        if !parent.is_absolute() || parent.canonicalize()? != parent {
            return Err(ErrorKind::InvalidInput.into());
        }
        let root = parent.join(DIRECTORY);
        let created = match DirBuilder::new().mode(0o700).create(&root) {
            Ok(()) => {
                File::open(parent)?.sync_all()?;
                true
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => false,
            Err(e) => return Err(e),
        };
        let directory = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(&root)?;
        if !owned(&directory.metadata()?, 0o700) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        exclusive(&directory)?;
        Ok(Self {
            root,
            directory,
            created,
        })
    }

    fn read(&self) -> io::Result<Vec<u8>> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(self.root.join(RECORD))?;
        let info = file.metadata()?;
        if !info.is_file() || info.nlink() != 1 || !owned(&info, 0o600) || info.len() > MAX_RECORD {
            return Err(ErrorKind::InvalidData.into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_RECORD + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 != info.len() {
            return Err(ErrorKind::InvalidData.into());
        }
        Ok(bytes)
    }

    fn write(&self, bytes: &[u8], recheck: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        if bytes.is_empty() || bytes.len() as u64 > MAX_RECORD {
            return Err(ErrorKind::InvalidData.into());
        }
        let pending = self.root.join("pending");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&pending)?;
        // The final freshness check follows the slow file sync. Never
        // roll back a visible rename, even if syncing the directory fails.
        let result = file
            .write_all(bytes)
            .and_then(|_| file.sync_all())
            .and_then(|_| recheck())
            .and_then(|_| fs::rename(&pending, self.root.join(RECORD)));
        if let Err(error) = result {
            fs::remove_file(pending)?;
            return Err(error);
        }
        self.directory.sync_all()
    }

    fn state(&self, installed: &[u8]) -> Result<SecurityState, tls::Error> {
        if self.created {
            let initial = SecurityState::install(installed)?;
            self.write(&initial.record(), || Ok(()))
                .map_err(|_| tls::Error::Certificate)?;
            return Ok(initial);
        }
        let bytes = self.read().map_err(|_| tls::Error::Certificate)?;
        SecurityState::restore(installed, &bytes)
    }
}

/// Refresh under a single service-owned lock. The worker receives only
/// authenticated data after the record and its directory have been synced.
fn refresh(
    parent: &Path,
    installed: &[u8],
    fetch: impl FnMut(SecurityFile) -> Result<Vec<u8>, tls::Error>,
) -> Result<Current, tls::Error> {
    let store = Store::open(parent).map_err(|_| tls::Error::Certificate)?;
    let state = store.state(installed)?;
    if let Ok(valid) = state.trust() {
        return Ok(Current {
            trust: valid,
            record: state.record().into(),
        });
    }
    let next = state.renew(
        |record| {
            store
                .write(record, || Ok(()))
                .map_err(|_| tls::Error::Certificate)
        },
        fetch,
    )?;
    let trust = next.trust()?;
    store
        .write(&next.record(), || {
            trust
                .check()
                .map_err(|_| io::Error::from(ErrorKind::InvalidData))
        })
        .map_err(|_| tls::Error::Certificate)?;
    trust.check()?;
    Ok(Current {
        trust,
        record: next.record().into(),
    })
}
