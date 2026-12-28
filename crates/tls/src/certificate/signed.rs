//! Shared signed-list validation and rollback protection.
use super::Moment;
#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
use super::transparency::list;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) mod crl;
pub(super) mod scope;

/// Every cause ends the hop. The names let tests prove which rule refused.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Refusal {
    Clock,
    /// The clock moved back since an earlier reading.
    Regressed,
    /// Some bytes do not match their reviewed digest.
    Changed,
    #[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
    List(list::Refusal),
    /// The log list is older than one held before.
    #[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
    Version,
    /// The log list was fetched in the future or at least seven days ago.
    Stale,
    /// A revocation list is malformed or outside the supported profile.
    Status,
    Signature,
    Number,
    /// A revocation list is from the future or expired, or we fetched it at
    /// least a day ago.
    Issued,
    /// A revocation list belongs to another issuer.
    Scope,
}

pub(super) struct Clock {
    clock: fn() -> SystemTime,
    latest: AtomicU64,
}

impl Clock {
    pub fn new(clock: fn() -> SystemTime) -> Self {
        Self {
            clock,
            latest: AtomicU64::new(0),
        }
    }

    pub fn now(&self) -> Result<Moment, Refusal> {
        let now = (self.clock)();
        let second = now
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Refusal::Clock)?
            .as_secs();
        // Remember even a reading that is refused below. Otherwise moving
        // the clock back could revive evidence that was seen to expire.
        if self.latest.fetch_max(second, Ordering::SeqCst) > second {
            return Err(Refusal::Regressed);
        }
        Moment::check(now).map_err(|_| Refusal::Clock)
    }
}

impl From<Refusal> for super::admission::Refusal {
    fn from(reason: Refusal) -> Self {
        Self::Evidence(reason)
    }
}
