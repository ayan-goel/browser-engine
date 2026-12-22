use super::wire::Id;
use super::{Delivery, Error, Subresource};
use resources::Origin;
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

pub(super) struct Worker {
    pub id: Id,
    pub child: Child,
    pub remaining: usize,
}

impl Worker {
    pub fn terminate(&mut self) -> Result<(), Error> {
        if self.child.try_wait()?.is_none() {
            self.child.kill()?;
            self.child.wait()?;
        }
        Ok(())
    }

    pub fn exchange(
        &mut self,
        kind: Option<Subresource>,
        target: &str,
        initial: &Origin,
        stop: &AtomicBool,
    ) -> Result<Delivery, Error> {
        if stop.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        let id = self.id;
        let remaining = self.remaining;
        let mut input = self.child.stdin.take().ok_or(Error::Malformed)?;
        let mut output = self.child.stdout.take().ok_or(Error::Malformed)?;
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
                    .and_then(|_| id.read_reply(reader, kind, remaining, initial));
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
            Err(RecvTimeoutError::Disconnected) => return Err(Error::Malformed),
        }
    }
}
