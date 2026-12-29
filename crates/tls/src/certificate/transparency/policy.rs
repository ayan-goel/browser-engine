//! Apple's embedded receipt counts, as interpreted in ADR 113.

use super::{
    Failure,
    precert::Lifetime,
    snapshot::{Log, State},
};
use std::collections::BTreeSet;

fn current(state: State) -> bool {
    matches!(state, State::Qualified | State::Usable | State::Readonly)
}

/// Judges one receipt's time against the clock and its log's state.
pub(super) fn eligible(state: State, issued_ms: u64, now: u64) -> bool {
    // Receipts have millisecond times and the checked clock has whole
    // seconds. Rounding the clock down can only refuse a receipt early.
    if issued_ms > now.saturating_mul(1000) {
        return false;
    }
    match state {
        // A retired log vouches only for what it accepted before retiring.
        State::Retired { at_ms } => issued_ms < at_ms,
        state => current(state),
    }
}

/// `counted` holds distinct logs whose receipts are eligible and verified.
pub(super) fn admit(
    logs: &[Log],
    counted: impl Iterator<Item = usize>,
    lifetime: Lifetime,
) -> Result<(), Failure> {
    let required = match lifetime.days() {
        Some(1..=180) => 2,
        Some(181..=398) => 3,
        _ => return Err(Failure::Lifetime),
    };
    // A log without a known stable operator earns nothing (ADR 113).
    let known: Vec<_> = counted
        .filter_map(|index| {
            logs[index]
                .operator
                .map(|operator| (operator, &logs[index]))
        })
        .collect();
    let operators: BTreeSet<_> = known.iter().map(|(operator, _)| operator).collect();

    // Pick a current log and one from another operator. Any distinct third
    // log still fits the longer tier's cap of two per operator, so a retired
    // log presented first can never crowd out a sufficient subset.
    if known.len() < required {
        Err(Failure::TooFewLogs)
    } else if !known.iter().any(|(_, log)| current(log.state)) {
        Err(Failure::NoCurrentLog)
    } else if operators.len() < 2 {
        Err(Failure::OneOperator)
    } else {
        Ok(())
    }
}
