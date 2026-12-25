#[cfg(test)]
mod migration;
#[cfg(test)]
mod restart;

use super::{Change, Error, Mode, Snapshot, codec};
use std::fs::{self, DirBuilder, File, Metadata, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

pub struct Store {
    directory: File,
    root: PathBuf,
}

impl Store {
    /// The shell supplies an existing private application directory on a
    /// local volume. Run all operations on one background worker.
    pub fn open(parent: &Path, mode: Mode) -> Result<Self, Error> {
        if mode == Mode::Private {
            return Err(Error::Private);
        }
        if !parent.is_absolute() || !owned_directory(parent)? {
            return Err(Error::UnsafePath);
        }
        let root = parent.join("OfflineReader");
        match DirBuilder::new().mode(0o700).create(&root) {
            Ok(()) => File::open(parent)?.sync_all()?,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.into()),
        }
        if !owned_directory(&root)? {
            return Err(Error::UnsafePath);
        }
        // Lock the directory, since rename replaces the file's inode. A
        // process exit releases this lock without leaving a stale lock file.
        let directory = File::open(&root)?;
        lock(&directory)?;
        Ok(Self { root, directory })
    }

    pub fn load(&self) -> Result<Snapshot, Error> {
        let path = self.root.join("records");
        let snapshot = if regular_file(&path)? {
            let mut bytes = Vec::new();
            File::open(path)?
                .take(codec::LIMIT as u64 + 1)
                .read_to_end(&mut bytes)?;
            codec::decode(&bytes)?
        } else {
            Snapshot::default()
        };
        // INVARIANT: Only the renamed file committed. Discard a failed stage
        // after validating the current schema, even if that stage looks valid.
        self.discard_stage()?;
        Ok(snapshot)
    }

    pub fn edit(&mut self, expected: u64, change: Change<'_>) -> Result<Snapshot, Error> {
        let snapshot = self.load()?.next(Mode::Normal, expected, change)?;
        let pending = self.stage(&snapshot)?;
        if let Err(e) = fs::rename(pending, self.root.join("records")) {
            self.discard_stage()?;
            return Err(e.into());
        }
        // Rename is visible already. Failure here means the caller must
        // reload, never roll back or automatically resubmit the old edit.
        self.directory
            .sync_all()
            .map_err(|_| Error::DurabilityUnknown)?;
        Ok(snapshot)
    }

    fn stage(&self, snapshot: &Snapshot) -> Result<PathBuf, Error> {
        let pending = self.root.join("pending");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&pending)?;
        let write = file
            .write_all(&codec::encode(snapshot))
            .and_then(|_| file.sync_all());
        if let Err(e) = write {
            self.discard_stage()?;
            return Err(e.into());
        }
        Ok(pending)
    }

    fn discard_stage(&self) -> Result<(), Error> {
        let pending = self.root.join("pending");
        if regular_file(&pending)? {
            fs::remove_file(pending)?;
            self.directory.sync_all()?;
        }
        Ok(())
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        // A launch can temporarily duplicate this descriptor before exec.
        // Unlock when the owner retires so the next transaction need not
        // wait for an unrelated child to close its copy.
        const LOCK_UN: i32 = 8;
        // SAFETY: The directory is still owned exclusively by this Store.
        // Closing the last descriptor remains the fallback on system error.
        let _ = unsafe { flock(self.directory.as_raw_fd(), LOCK_UN) };
    }
}

fn owned_directory(path: &Path) -> Result<bool, Error> {
    let info = fs::symlink_metadata(path)?;
    Ok(info.is_dir() && private(&info))
}

fn regular_file(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(info) if info.is_file() && info.nlink() == 1 && private(&info) => Ok(true),
        Ok(_) => Err(Error::UnsafePath),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

// Rust 1.88 predates File::try_lock. Both supported test hosts provide
// these Unix calls with the same ABI and exclusive, nonblocking flag bits.
unsafe extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
    fn geteuid() -> u32;
}

fn private(info: &Metadata) -> bool {
    // SAFETY: geteuid takes no arguments and has no caller preconditions.
    info.uid() == unsafe { geteuid() } && info.mode() & 0o077 == 0
}

fn lock(directory: &File) -> Result<(), Error> {
    const LOCK_EX: i32 = 2;
    const LOCK_NB: i32 = 4;
    // SAFETY: The descriptor stays open for this call and until Store drops.
    if unsafe { flock(directory.as_raw_fd(), LOCK_EX | LOCK_NB) } == 0 {
        return Ok(());
    }
    match io::Error::last_os_error().kind() {
        ErrorKind::WouldBlock => Err(Error::Busy),
        _ => Err(Error::Io),
    }
}

impl From<io::Error> for Error {
    fn from(_: io::Error) -> Self {
        // Keep local paths and record contents out of diagnostics.
        Error::Io
    }
}
