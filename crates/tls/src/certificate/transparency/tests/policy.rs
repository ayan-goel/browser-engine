//! Compare the shipped counting rule with the separate ADR 113 model.
use super::*;
use model::{Input, Outcome, Scenario};
use precert::Lifetime;

#[expect(
    dead_code,
    reason = "This comparison only needs the hypothetical input."
)]
#[path = "../../../../tests/transparency/model.rs"]
mod model;

const DAY: u64 = 86_400;
const NOW: u64 = 100 * DAY;
const RETIRED_MS: u64 = 25 * DAY * 1000;
const LOGS: &[(Option<char>, model::State)] = &[
    (Some('A'), model::State::Usable),
    (Some('B'), model::State::Qualified),
    (Some('A'), model::State::Readonly),
    (Some('B'), model::State::Retired { at_ms: RETIRED_MS }),
    (Some('A'), model::State::Retired { at_ms: RETIRED_MS }),
    (Some('C'), model::State::Pending),
    (Some('C'), model::State::Rejected),
    (None, model::State::Usable),
];

fn state(state: model::State) -> State {
    match state {
        model::State::Pending => State::Pending,
        model::State::Qualified => State::Qualified,
        model::State::Usable => State::Usable,
        model::State::Readonly => State::Readonly,
        model::State::Retired { at_ms } => State::Retired { at_ms },
        model::State::Rejected => State::Rejected,
    }
}

fn outcome(result: Result<(), Failure>) -> Outcome {
    match result {
        Ok(()) => Outcome::CountsOnly,
        Err(Failure::Lifetime) => Outcome::UnsupportedLifetime,
        Err(Failure::TooFewLogs) => Outcome::TooFewLogs,
        Err(Failure::NoCurrentLog) => Outcome::NoCurrentLog,
        Err(Failure::OneOperator) => Outcome::OneOperator,
        Err(other) => panic!("counting cannot return {other:?}"),
    }
}

#[test]
fn every_combination_of_logs_agrees_with_the_model() {
    let key = &config(VECTOR.keys)[0];
    let keys: Vec<_> = (0..LOGS.len() as u16)
        .map(|index| [&key[..89], &index.to_be_bytes()].concat())
        .collect();
    let entries: Vec<_> = LOGS
        .iter()
        .zip(&keys)
        .map(|(&(operator, status), key)| Entry {
            operator: operator.map(|name| name as u16),
            state: state(status),
            ..usable(key)
        })
        .collect();
    let snapshot = Snapshot::new(&entries, NOW, Verified::Fixture).unwrap();
    let mut admitted = 0;
    // Both tiers, the 180 and 398 day limits, and a reversed interval.
    for seconds in [0, 1, 180 * DAY, 180 * DAY + 1, 398 * DAY, 398 * DAY + 1] {
        let lifetime = Lifetime {
            not_before: 10 * DAY,
            not_after: 10 * DAY + seconds - u64::from(seconds > 0),
        };
        let lifetime = if seconds == 0 {
            Lifetime {
                not_after: 1,
                ..lifetime
            }
        } else {
            lifetime
        };
        let scenario = Scenario {
            not_before_s: lifetime.not_before,
            not_after_s: lifetime.not_after,
            now_ms: NOW * 1000,
            snapshot_ms: Some(NOW * 1000),
            logs: LOGS,
        };
        for issued_ms in [RETIRED_MS - 1, RETIRED_MS, NOW * 1000, NOW * 1000 + 1] {
            for subset in 0..1_u32 << LOGS.len() {
                let chosen = (0..LOGS.len()).filter(|log| subset >> log & 1 == 1);
                let inputs: Vec<_> = chosen
                    .clone()
                    .map(|log| Input::HypotheticalEmbedded { log, issued_ms })
                    .collect();
                let counted: Vec<_> = chosen
                    .filter(|&log| {
                        super::super::policy::eligible(snapshot.logs()[log].state, issued_ms, NOW)
                    })
                    .collect();
                let actual = outcome(super::super::policy::admit(
                    snapshot.logs(),
                    counted.into_iter(),
                    lifetime,
                ));
                assert_eq!(
                    actual,
                    scenario.model(&inputs),
                    "{subset:b} {issued_ms} {seconds}"
                );
                admitted += u32::from(actual == Outcome::CountsOnly);
            }
        }
    }
    // Guard against a comparison in which nothing ever succeeds.
    assert!(admitted > 100);
}

#[test]
fn a_huge_clock_cannot_overflow_into_eligibility() {
    assert!(super::super::policy::eligible(
        State::Usable,
        u64::MAX,
        u64::MAX
    ));
    assert!(!super::super::policy::eligible(State::Usable, 1_001, 1));
    assert!(super::super::policy::eligible(State::Usable, 1_000, 1));
}
