use super::Host;
use session::{BrokerFailure, Effect, Event, Reason, Received, Ticket};

/// The kinds of effect in order, which is what a host acts on.
pub fn kinds(effects: &[Effect]) -> Vec<&'static str> {
    let kind = |effect: &Effect| match effect {
        Effect::Open { .. } => "open",
        Effect::Scan { .. } => "scan",
        Effect::Script { .. } => "script",
        Effect::Fetch { .. } => "fetch",
        Effect::Raster { .. } => "raster",
        Effect::Commit { .. } => "commit",
        Effect::Show { .. } => "show",
        Effect::Discard { .. } => "discard",
        Effect::Move { .. } => "move",
        Effect::Omit { .. } => "omit",
        Effect::Cancel { .. } => "cancel",
        Effect::Fail { .. } => "fail",
    };
    effects.iter().map(kind).collect()
}

pub fn failure(effects: &[Effect]) -> (Reason, Option<&str>, Option<u64>) {
    let find = |effect: &'static str| kinds(effects).iter().position(|k| *k == effect);
    let Some(Effect::Fail {
        reason,
        destination,
        retry,
        ..
    }) = find("fail").map(|i| &effects[i])
    else {
        panic!("no failure in {:?}", kinds(effects));
    };
    (*reason, destination.as_deref(), *retry)
}

pub fn broker(host: &Host, operation: u64, result: Result<Received, BrokerFailure>) -> Event {
    let (last, _) = host.waiting.last().unwrap();
    Event::Broker {
        ticket: Ticket {
            document: last.document,
            operation,
        },
        result,
    }
}
