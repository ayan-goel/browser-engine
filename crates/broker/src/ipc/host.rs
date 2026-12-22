use super::wire::{Id, TOTAL};
use super::{Delivery, Error, Subresource};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

/// Controlled harness only. Use a fresh tab number, an absolute path to
/// the trusted example and a background thread. Keep committed frames in
/// the caller and recheck the foreground generation before installing them.
pub struct Tab {
    path: PathBuf,
    tab: u64,
    last: u64,
    worker: Option<Worker>,
}

impl Tab {
    pub fn new(tab: u64, executable: &Path) -> Result<Self, Error> {
        if !executable.is_absolute() || tab == 0 {
            return Err(Error::Denied);
        }
        Ok(Self {
            path: executable.into(),
            tab,
            last: 0,
            worker: None,
        })
    }

    pub fn navigate(
        &mut self,
        document: u64,
        url: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        if document <= self.last {
            return Err(Error::Stale);
        }
        // Burn the generation before launch. Failure cannot restore old
        // authority or permit an automatic retry with the same identity.
        self.last = document;
        self.close()?;
        if stop.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        let id = Id::first(self.tab, document)?;
        let child = Command::new(&self.path)
            .arg("--child")
            .arg(self.tab.to_string())
            .arg(document.to_string())
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        self.worker = Some(Worker {
            id,
            child,
            remaining: TOTAL,
        });
        self.exchange(None, url, stop)
    }

    pub fn fetch(
        &mut self,
        document: u64,
        kind: Subresource,
        reference: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        if document != self.last {
            return Err(Error::Stale);
        }
        let worker = self.worker.as_mut().ok_or(Error::Stale)?;
        worker.id = worker.id.next()?;
        self.exchange(Some(kind), reference, stop)
    }

    fn exchange(
        &mut self,
        kind: Option<Subresource>,
        target: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        let worker = self.worker.as_mut().ok_or(Error::Stale)?;
        let result = worker.exchange(kind, target, stop);
        // Stop can race the I/O thread's final join after a complete reply.
        if stop.load(Ordering::Acquire) {
            self.close()?;
            return Err(Error::Cancelled);
        }
        match &result {
            Ok(delivery) => worker.remaining -= delivery.body.len(),
            Err(Error::Denied | Error::Missing | Error::Failed) if kind.is_some() => {}
            // A broken or stopped pipe loses synchronization. Never reuse it
            // for another request, even if a late reply was already buffered.
            Err(_) => self.close()?,
        }
        result
    }

    pub fn close(&mut self) -> Result<(), Error> {
        if let Some(mut worker) = self.worker.take() {
            worker.terminate()?;
        }
        Ok(())
    }
}

impl Drop for Tab {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

struct Worker {
    id: Id,
    child: Child,
    remaining: usize,
}

impl Worker {
    fn terminate(&mut self) -> Result<(), Error> {
        if self.child.try_wait()?.is_none() {
            self.child.kill()?;
            self.child.wait()?;
        }
        Ok(())
    }

    fn exchange(
        &mut self,
        kind: Option<Subresource>,
        target: &str,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        if stop.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        let id = self.id;
        let remaining = self.remaining;
        let mut input = self.child.stdin.take().ok_or(Error::Failed)?;
        let mut output = self.child.stdout.take().ok_or(Error::Failed)?;
        let deadline = Instant::now() + Duration::from_secs(5);
        let result = thread::scope(|scope| {
            // Bound both writing and reading. The watchdog retains the child
            // handle so cancellation can unblock either pipe before joining.
            let (tx, rx) = mpsc::sync_channel(1);
            let writer = &mut input;
            let reader = &mut output;
            thread::Builder::new().spawn_scoped(scope, move || {
                let reply = id
                    .write_request(writer, kind, target)
                    .and_then(|_| id.read_reply(reader, kind, remaining));
                let _ = tx.send(reply);
            })?;
            let reply = receive(rx, deadline, stop);
            if matches!(reply, Err(Error::Timeout | Error::Cancelled)) {
                self.terminate()?;
            }
            reply
        });
        self.child.stdin = Some(input);
        self.child.stdout = Some(output);
        result
    }
}

pub(super) fn receive(
    rx: mpsc::Receiver<Result<Delivery, Error>>,
    deadline: Instant,
    stop: &AtomicBool,
) -> Result<Delivery, Error> {
    // Check again after each wake, even on success. A completed message
    // must lose to a stop or expiry that occurred while waiting.
    let check = || {
        if stop.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        deadline
            .checked_duration_since(Instant::now())
            .ok_or(Error::Timeout)
    };
    loop {
        match rx.recv_timeout(check()?.min(Duration::from_millis(5))) {
            Ok(reply) => {
                check()?;
                return reply;
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return Err(Error::Failed),
        }
    }
}
