//! Test-only arithmetic for ADR 113. No result authenticates an SCT or a server.

use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(super) enum State {
    Pending,
    Qualified,
    Usable,
    Readonly,
    Retired { at_ms: u64 },
    Rejected,
}

#[derive(Clone, Copy)]
pub(super) enum Input {
    HypotheticalEmbedded { log: usize, issued_ms: u64 },
    MetadataOnly,
    BadSignature,
    UnsupportedVersion,
    TlsExtension,
    StapledOcsp,
}

#[derive(Debug, PartialEq)]
pub(super) enum Outcome {
    UnusableList,
    UnsupportedLifetime,
    TooFewLogs,
    NoCurrentLog,
    OneOperator,
    CountsOnly,
}

#[derive(Clone, Copy)]
pub(super) struct Scenario {
    pub not_before_s: u64,
    pub not_after_s: u64,
    pub now_ms: u64,
    pub snapshot_ms: Option<u64>,
    pub logs: &'static [(Option<char>, State)],
}

impl Scenario {
    fn required_logs(self) -> Option<usize> {
        // Apple counts both validity endpoints. One extra second above
        // 180 days moves the certificate into the three-log tier.
        let seconds = self
            .not_after_s
            .checked_sub(self.not_before_s)?
            .checked_add(1)?;
        match seconds.div_ceil(86_400) {
            1..=180 => Some(2),
            181..=398 => Some(3),
            _ => None,
        }
    }

    pub fn model(self, inputs: &[Input]) -> Outcome {
        // ADR 113 borrows Chrome's timeout as a local refusal threshold.
        // Neither the root clock nor a future list can extend this interval.
        let age = self.snapshot_ms.and_then(|at| self.now_ms.checked_sub(at));
        if age.is_none_or(|ms| ms >= 70 * 86_400_000) {
            return Outcome::UnusableList;
        }
        let Some(required) = self.required_logs() else {
            return Outcome::UnsupportedLifetime;
        };

        let mut logs = BTreeSet::new();
        let mut operators = BTreeSet::new();
        let mut current = false;
        for &input in inputs {
            // INVARIANT: No webpki observation can supply an assumed SCT.
            // Only authored examples participate in the counting exercise.
            let Input::HypotheticalEmbedded { log, issued_ms } = input else {
                continue;
            };
            let Some(&(Some(operator), state)) = self.logs.get(log) else {
                continue;
            };
            if issued_ms > self.now_ms {
                continue;
            }
            match state {
                State::Qualified | State::Usable | State::Readonly => current = true,
                State::Retired { at_ms } if issued_ms < at_ms => {}
                State::Retired { .. } | State::Pending | State::Rejected => continue,
            }
            logs.insert(log);
            operators.insert(operator);
        }

        // Pick a current log and one from another operator. Any distinct
        // third log still fits the longer tier's two-per-operator cap.
        if logs.len() < required {
            Outcome::TooFewLogs
        } else if !current {
            Outcome::NoCurrentLog
        } else if operators.len() < 2 {
            Outcome::OneOperator
        } else {
            Outcome::CountsOnly
        }
    }
}
