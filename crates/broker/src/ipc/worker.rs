use super::launch::{self, Child};
use super::wire::Id;
use super::{Delivery, Error, Subresource};
use resources::Origin;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub(super) struct Worker {
    pub id: Id,
    pub child: Child,
    pub remaining: usize,
}

pub(crate) struct Budget<'a> {
    stop: &'a AtomicBool,
    pub(super) deadline: Instant,
    #[cfg(test)]
    pub(super) blocked: Option<&'a dyn Fn(bool) -> Instant>,
}

impl<'a> Budget<'a> {
    pub(crate) fn new(stop: &'a AtomicBool) -> Self {
        Self {
            stop,
            deadline: Instant::now() + Duration::from_secs(5),
            #[cfg(test)]
            blocked: None,
        }
    }

    pub(crate) fn check(&self) -> Result<(), Error> {
        self.check_at(Instant::now())
    }

    fn check_at(&self, now: Instant) -> Result<(), Error> {
        if self.stop.load(Ordering::Acquire) {
            Err(Error::Cancelled)
        } else if now >= self.deadline {
            Err(Error::Timeout)
        } else {
            Ok(())
        }
    }

    pub(super) fn accept<T>(&self, reply: Result<T, Error>) -> Result<T, Error> {
        // Even fully buffered bytes lose to revocation or expiry during
        // decoding. No late result can replenish the exchange budget.
        self.check()?;
        reply
    }
}

impl Worker {
    pub fn exchange(
        &mut self,
        kind: Option<Subresource>,
        target: &str,
        initial: &Origin,
        budget: &mut Budget<'_>,
    ) -> Result<Delivery, Error> {
        budget.check()?;
        let request = Pipe {
            end: &mut self.child.input,
            budget,
        };
        self.id.write_request(request, kind, target)?;
        let response = Pipe {
            end: &mut self.child.output,
            budget,
        };
        self.id.read_reply(response, kind, self.remaining, initial)
    }
}

// Both parent ends are nonblocking. Keep the wait right and all pipe
// operations on the same owner, even if a peer never releases its end.
struct Pipe<'a, 'b, T> {
    end: &'a mut T,
    budget: &'a mut Budget<'b>,
}

impl<T: AsFd> Pipe<'_, '_, T> {
    fn transfer(
        &mut self,
        writing: bool,
        mut attempt: impl FnMut(&mut T) -> io::Result<usize>,
    ) -> io::Result<usize> {
        loop {
            // read_exact and write_all retry Interrupted internally. Return
            // a terminal error here and classify stop at the acceptance check.
            if self.budget.check().is_err() {
                return Err(io::ErrorKind::TimedOut.into());
            }
            match attempt(self.end) {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    #[cfg(test)]
                    if let Some(blocked) = self.budget.blocked {
                        self.budget.deadline = blocked(writing);
                    }
                    launch::wait_ready(self.end.as_fd(), writing, self.budget.deadline)?;
                }
                result => return result,
            }
        }
    }
}

impl<T: Read + AsFd> Read for Pipe<'_, '_, T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.transfer(false, |reader| reader.read(buf))
    }
}

impl<T: Write + AsFd> Write for Pipe<'_, '_, T> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.transfer(true, |writer| writer.write(buf))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.end.flush()
    }
}

#[test]
fn the_exchange_deadline_is_inclusive() {
    let stop = AtomicBool::new(false);
    let budget = Budget::new(&stop);
    let tick = Duration::from_nanos(1);
    assert_eq!(budget.check_at(budget.deadline - tick), Ok(()));
    assert_eq!(budget.check_at(budget.deadline), Err(Error::Timeout));
    assert_eq!(budget.check_at(budget.deadline + tick), Err(Error::Timeout));
    stop.store(true, Ordering::Release);
    assert_eq!(budget.check_at(budget.deadline), Err(Error::Cancelled));
}
