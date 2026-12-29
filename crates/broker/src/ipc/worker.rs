pub(super) mod record;
pub(super) mod update;
use super::launch::{self, Child, Confirm};
use super::wire::Id;
use super::{Contract, Delivery, Error, Subresource};
use resources::Origin;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(test)]
use std::time::Duration;
use std::time::Instant;

pub(super) struct Worker {
    pub id: Id,
    pub child: Child,
    pub remaining: usize,
}

pub enum LeaseState {
    Live,
    Stopped,
    Expired,
    Invalid,
}

pub struct Budget<'a> {
    caller: Option<&'a dyn Fn(bool) -> LeaseState>,
    partial: bool,
    stop: &'a AtomicBool,
    pub(super) deadline: Instant,
    #[cfg(test)]
    pub(super) blocked: Option<&'a dyn Fn(bool) -> Instant>,
}

impl<'a> Budget<'a> {
    pub(crate) fn new(stop: &'a AtomicBool) -> Self {
        Self::within(stop, Contract::Fixture)
    }

    pub(crate) fn within(stop: &'a AtomicBool, contract: Contract) -> Self {
        Self {
            stop,
            caller: None,
            partial: false,
            deadline: Instant::now() + contract.exchange(),
            #[cfg(test)]
            blocked: None,
        }
    }

    /// The signed harness checks its absolute clock in its own timebase.
    /// Poll synchronously without reentering the tab. Terminal states must
    /// persist. A true argument marks a blocked read after a reply prefix.
    pub fn leased(stop: &'a AtomicBool, caller: &'a dyn Fn(bool) -> LeaseState) -> Self {
        Self {
            caller: Some(caller),
            ..Self::new(stop)
        }
    }

    /// The same caller clock for the app's longer exchanges. The deadline
    /// here is an independent upper bound, never an extension of the caller's.
    pub fn leased_public(stop: &'a AtomicBool, caller: &'a dyn Fn(bool) -> LeaseState) -> Self {
        Self {
            caller: Some(caller),
            ..Self::within(stop, Contract::Public)
        }
    }

    pub(crate) fn check(&self) -> Result<(), Error> {
        self.check_at(Instant::now())
    }

    fn check_at(&self, now: Instant) -> Result<(), Error> {
        if let Some(caller) = self.caller {
            match caller(self.partial) {
                LeaseState::Live => {}
                LeaseState::Stopped => return Err(Error::Cancelled),
                LeaseState::Expired => return Err(Error::Timeout),
                LeaseState::Invalid => return Err(Error::Malformed),
            }
        }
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
    /// Confirm a held child, then let it run. No request has been written.
    pub fn admit(&mut self, confirm: Confirm, budget: &Budget<'_>) -> Result<(), Error> {
        let Child {
            output, process, ..
        } = &mut self.child;
        if !process.confirm(confirm, || launch::silent(output.as_fd())) {
            return Err(Error::Untrusted);
        }
        // A caller that left during the check must not start the child.
        budget.check()?;
        if process.resume() {
            Ok(())
        } else {
            Err(Error::Untrusted)
        }
    }

    pub fn exchange(
        &mut self,
        kind: Option<Subresource>,
        target: &str,
        initial: &Origin,
        budget: &mut Budget<'_>,
    ) -> Result<(Delivery, u8), Error> {
        budget.check()?;
        if !self.child.process.intact() {
            return Err(Error::Untrusted);
        }
        let request = Pipe {
            end: &mut self.child.input,
            received: false,
            budget,
        };
        self.id.write_request(request, kind, target)?;
        let response = Pipe {
            end: &mut self.child.output,
            received: false,
            budget,
        };
        let reply = self
            .id
            .read_receipt(response, kind, self.remaining, initial);
        // Even a well-formed reply is worthless from another image.
        if !self.child.process.intact() {
            return Err(Error::Untrusted);
        }
        reply
    }
}

// Both parent ends are nonblocking. Keep the wait right and all pipe
// operations on the same owner, even if a peer never releases its end.
struct Pipe<'a, 'b, T> {
    end: &'a mut T,
    received: bool,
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
                    // A notice requires a real prefix and a subsequent
                    // would-block. An empty pipe cannot certify child work.
                    self.budget.partial = self.received;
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
        let count = self.transfer(false, |reader| reader.read(buf))?;
        self.received |= count > 0;
        Ok(count)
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

#[test]
fn caller_can_shorten_but_never_extend_or_revive_a_buffered_reply() {
    let stop = AtomicBool::new(false);
    let live = Budget::leased(&stop, &|_| LeaseState::Live);
    assert_eq!(live.check_at(live.deadline), Err(Error::Timeout));
    let expired = Budget::leased(&stop, &|_| LeaseState::Expired);
    assert_eq!(expired.accept(Ok(42)), Err(Error::Timeout));
    let stopped = Budget::leased(&stop, &|_| LeaseState::Stopped);
    assert_eq!(stopped.accept(Ok(42)), Err(Error::Cancelled));
    let invalid = Budget::leased(&stop, &|_| LeaseState::Invalid);
    assert_eq!(invalid.accept(Ok(42)), Err(Error::Malformed));
}
