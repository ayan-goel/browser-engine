//! One log entry: its identity, state, accepted expiry dates and history.

use super::super::{
    precert::{instant, number},
    snapshot::State,
};
use super::{
    Refusal, base64, clean,
    fields::{Fields, array, flag, positive, text},
    json::Value,
};
use ring::digest::{SHA256, digest};

pub(super) struct Record {
    pub spki: Vec<u8>,
    /// False once any earlier operator is listed (ADR 239).
    pub stable: bool,
    pub state: State,
    pub expiry: Option<(u64, u64)>,
}

/// How a log publishes its tree. Receipts look the same either way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Plain,
    Tiled,
}

/// `checked` is the second of our fetch. Nothing in the list may be later,
/// except the certificate expiry dates that a log accepts.
pub(super) fn read(
    value: Value,
    kind: Kind,
    checked: u64,
    list_version: u64,
) -> Result<Record, Refusal> {
    let mut fields = Fields::of(value)?;
    for ignored in ["description", "dns"] {
        fields.note(ignored)?;
    }
    // We never contact a log, so its addresses only have to be text.
    let addresses: &[&str] = match kind {
        Kind::Plain => &["url"],
        Kind::Tiled => &["submission_url", "monitoring_url"],
    };
    for name in addresses {
        text(fields.required(name)?)?;
    }
    if let Some(restricted) = fields.optional("tls_only") {
        flag(restricted)?;
    }
    positive(fields.required("mmd")?)?;

    let id = decoded(fields.required("log_id")?)?;
    let spki = decoded(fields.required("key")?)?;
    // The set derives each ID from its key. Compare the listed one as well,
    // since a mismatch means that one of the two is not what Apple reviewed.
    if id != digest(&SHA256, &spki).as_ref() {
        return Err(Refusal::Identity);
    }

    let mut state = state(fields.required("state")?, checked, list_version)?;
    if let Some(kind) = fields.optional("log_type") {
        match text(kind)?.as_str() {
            "prod" => {}
            // Keep the entry so that a repeat of its key still conflicts,
            // but never let a test or monitoring log vouch for anything.
            "test" | "monitoring_only" => state = State::Rejected,
            _ => return Err(Refusal::Kind),
        }
    }
    let record = Record {
        spki,
        state,
        stable: stable(fields.optional("previous_operators"), checked)?,
        expiry: fields
            .optional("temporal_interval")
            .map(interval)
            .transpose()?,
    };
    fields.finish()?;
    Ok(record)
}

fn decoded(value: Value) -> Result<Vec<u8>, Refusal> {
    base64::decode(&text(value)?).ok_or(Refusal::Identity)
}

fn state(value: Value, checked: u64, list_version: u64) -> Result<State, Refusal> {
    let Value::Object(mut members) = value else {
        return Err(Refusal::Type);
    };
    // Two states at once would let the reader choose the better one.
    let Some((name, detail)) = members.pop().filter(|_| members.is_empty()) else {
        return Err(Refusal::State);
    };
    let mut fields = Fields::of(detail)?;
    // A transition cannot belong to a later revision than the list
    // reporting it. Check this even for logs that earn no credit.
    let entered = text(fields.required("version")?)?;
    if !matches!(super::json::integer(&entered), Some(v) if v > 0 && v <= list_version) {
        return Err(Refusal::Version);
    }
    let since = past(fields.required("timestamp")?, checked)?;
    let state = match name.as_str() {
        "pending" => State::Pending,
        "qualified" => State::Qualified,
        "usable" => State::Usable,
        "readonly" => {
            fields
                .optional("final_tree_head")
                .map(tree_head)
                .transpose()?;
            State::Readonly
        }
        "retired" => State::Retired {
            at_ms: since * 1000,
        },
        "rejected" => State::Rejected,
        _ => return Err(Refusal::State),
    };
    fields.finish()?;
    Ok(state)
}

/// Documented for read-only logs. We make no inclusion proofs, so check its
/// shape and drop it.
fn tree_head(value: Value) -> Result<(), Refusal> {
    let mut fields = Fields::of(value)?;
    if decoded(fields.required("sha256_root_hash")?)?.len() != 32 {
        return Err(Refusal::Identity);
    }
    // An empty tree is documented, so zero is fine here.
    let Value::Number(_) = fields.required("tree_size")? else {
        return Err(Refusal::Type);
    };
    fields.finish()
}

fn interval(value: Value) -> Result<(u64, u64), Refusal> {
    let mut fields = Fields::of(value)?;
    let start = second(fields.required("start_inclusive")?)?;
    let end = second(fields.required("end_exclusive")?)?;
    fields.finish()?;
    if start >= end {
        return Err(Refusal::Interval);
    }
    Ok((start, end))
}

fn stable(history: Option<Value>, checked: u64) -> Result<bool, Refusal> {
    let Some(history) = history else {
        return Ok(true);
    };
    let history = array(history)?;
    let stable = history.is_empty();
    for value in history {
        let mut fields = Fields::of(value)?;
        clean(&text(fields.required("name")?)?)?;
        past(fields.required("end_time")?, checked)?;
        fields.finish()?;
    }
    Ok(stable)
}

fn past(value: Value, checked: u64) -> Result<u64, Refusal> {
    let at = second(value)?;
    // A scheduled change would need a policy of its own. Refuse it.
    if at > checked {
        return Err(Refusal::Future);
    }
    Ok(at)
}

/// Exactly `YYYY-MM-DDTHH:MM:SSZ`, the one form the list uses.
fn second(value: Value) -> Result<u64, Refusal> {
    let text = text(value)?;
    let parse = || {
        let bytes: &[u8; 20] = text.as_bytes().try_into().ok()?;
        let &[
            a,
            b,
            c,
            d,
            b'-',
            e,
            f,
            b'-',
            g,
            h,
            b'T',
            i,
            j,
            b':',
            k,
            l,
            b':',
            m,
            n,
            b'Z',
        ] = bytes
        else {
            return None;
        };
        instant(
            number(&[a, b, c, d])?,
            &[[e, f], [g, h], [i, j], [k, l], [m, n]],
        )
    };
    parse().ok_or(Refusal::Time)
}
