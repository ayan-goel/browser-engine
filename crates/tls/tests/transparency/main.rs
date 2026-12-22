mod model;

use model::{Input::*, Outcome::*, Scenario, State::*};
use rustls_pki_types::CertificateDer;
use webpki::EndEntityCert;

// Fixed relative times keep day rounding and millisecond cutoffs reproducible.
// Each slot is one synthetic log with a stable operator, or no attribution.
const DAY: u64 = 86_400;
const NOW: u64 = 100 * DAY * 1000;
const RETIREMENT: u64 = 25 * DAY * 1000;
const SHORT: Scenario = Scenario {
    not_before_s: 10 * DAY,
    not_after_s: 190 * DAY - 1,
    now_ms: NOW,
    snapshot_ms: Some(NOW),
    logs: &[
        (Some('A'), Usable),
        (Some('B'), Qualified),
        (Some('A'), Readonly),
        (Some('A'), Usable),
        (Some('B'), Retired { at_ms: RETIREMENT }),
        (Some('A'), Retired { at_ms: RETIREMENT }),
        (Some('C'), Pending),
        (Some('C'), Rejected),
        (None, Usable),
        (Some('A'), Retired { at_ms: RETIREMENT }),
    ],
};
const LONG: Scenario = Scenario {
    not_after_s: SHORT.not_after_s + 1,
    ..SHORT
};

fn embedded(log: usize) -> model::Input {
    HypotheticalEmbedded {
        log,
        issued_ms: RETIREMENT - 1,
    }
}

#[test]
fn count_both_seconds_and_round_partial_days_up() {
    let pair = [embedded(0), embedded(1)];
    let triple = [embedded(0), embedded(1), embedded(2)];
    for seconds in [
        180 * DAY - 1,
        180 * DAY,
        180 * DAY + 1,
        181 * DAY,
        398 * DAY - 1,
        398 * DAY,
    ] {
        let case = Scenario {
            not_after_s: SHORT.not_before_s + seconds - 1,
            ..SHORT
        };
        let expected = if seconds <= 180 * DAY {
            CountsOnly
        } else {
            TooFewLogs
        };
        assert_eq!(case.model(&pair), expected, "{seconds}");
        assert_eq!(case.model(&triple), CountsOnly, "{seconds}");
    }
    for (start, end) in [(0, 398 * DAY), (2, 1), (0, u64::MAX)] {
        let case = Scenario {
            not_before_s: start,
            not_after_s: end,
            ..SHORT
        };
        assert_eq!(case.model(&triple), UnsupportedLifetime);
    }
}

#[test]
fn only_eligible_logs_with_known_operators_contribute() {
    // Pair each current state with a retired log so it alone has to
    // satisfy the current-log requirement.
    for (current, retired) in [(0, 4), (1, 5), (2, 4)] {
        assert_eq!(
            SHORT.model(&[embedded(current), embedded(retired)]),
            CountsOnly
        );
    }
    for log in [6, 7, 8, usize::MAX] {
        assert_eq!(SHORT.model(&[embedded(0), embedded(log)]), TooFewLogs);
    }
}

#[test]
fn duplicates_and_one_operator_cannot_fill_either_tier() {
    let repeat = HypotheticalEmbedded {
        log: 0,
        issued_ms: NOW,
    };
    assert_eq!(SHORT.model(&[embedded(0), repeat]), TooFewLogs);
    assert_eq!(LONG.model(&[embedded(0), embedded(1), repeat]), TooFewLogs);
    assert_eq!(SHORT.model(&[embedded(0), embedded(2)]), OneOperator);
    assert_eq!(
        LONG.model(&[embedded(0), embedded(2), embedded(3)]),
        OneOperator
    );
}

#[test]
fn a_current_log_can_replace_a_retired_log_of_the_same_operator() {
    // A greedy cap could spend both operator A slots before seeing the
    // current log. The valid subset must survive either presentation order.
    let mut inputs = [embedded(5), embedded(9), embedded(4), embedded(0)];
    assert_eq!(SHORT.model(&inputs), CountsOnly);
    assert_eq!(LONG.model(&inputs), CountsOnly);
    inputs.reverse();
    assert_eq!(SHORT.model(&inputs), CountsOnly);
    assert_eq!(LONG.model(&inputs), CountsOnly);
}

#[test]
fn retirement_is_exclusive_and_retired_logs_alone_never_suffice() {
    assert_eq!(SHORT.model(&[embedded(4), embedded(5)]), NoCurrentLog);
    assert_eq!(
        LONG.model(&[embedded(4), embedded(5), embedded(9)]),
        NoCurrentLog
    );
    for (issued_ms, expected) in [
        (RETIREMENT - 1, CountsOnly),
        (RETIREMENT, TooFewLogs),
        (RETIREMENT + 1, TooFewLogs),
    ] {
        let retired = HypotheticalEmbedded { log: 4, issued_ms };
        assert_eq!(SHORT.model(&[embedded(0), retired]), expected);
        assert_eq!(
            SHORT.model(&[embedded(0), retired, embedded(4)]),
            CountsOnly
        );
    }
}

#[test]
fn list_age_is_independent_of_the_root_review_window() {
    let cutoff = NOW - 70 * DAY * 1000;
    let pair = [embedded(0), embedded(1)];
    for snapshot_ms in [None, Some(NOW + 1), Some(cutoff), Some(cutoff - 1)] {
        assert_eq!(
            Scenario {
                snapshot_ms,
                ..SHORT
            }
            .model(&pair),
            UnusableList
        );
    }
    let fresh = Scenario {
        snapshot_ms: Some(cutoff + 1),
        ..SHORT
    };
    assert_eq!(fresh.model(&pair), CountsOnly);
    for (issued_ms, expected) in [(NOW, CountsOnly), (NOW + 1, TooFewLogs)] {
        let second = HypotheticalEmbedded { log: 1, issued_ms };
        assert_eq!(SHORT.model(&[embedded(0), second]), expected);
    }
}

#[test]
fn missing_unsupported_and_invalid_inputs_cannot_supply_a_second_log() {
    assert_eq!(SHORT.model(&[]), TooFewLogs);
    for input in [
        MetadataOnly,
        BadSignature,
        UnsupportedVersion,
        TlsExtension,
        StapledOcsp,
    ] {
        assert_eq!(SHORT.model(&[embedded(0), input]), TooFewLogs);
    }
}

#[test]
fn historical_webpki_observations_are_metadata_only() {
    let amazon = include_bytes!("../chains/amazon/valid.rootca3.demo.amazontrust.com.cer");
    let tubitak = include_bytes!("../chains/tubitak/subj.der");
    for (bytes, count) in [(amazon.as_slice(), 3), (tubitak.as_slice(), 0)] {
        let der = CertificateDer::from_slice(bytes);
        let leaf = EndEntityCert::try_from(&der).unwrap();
        let observations: Vec<_> = leaf
            .sct_log_timestamps()
            .unwrap()
            .map(|entry| entry.map(|_| MetadataOnly).unwrap())
            .collect();
        assert_eq!(observations.len(), count);
        assert_eq!(SHORT.model(&observations), TooFewLogs);
    }
}
