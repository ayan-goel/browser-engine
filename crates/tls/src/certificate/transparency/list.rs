//! Reads a reviewed CT log list into a log set (ADR 240).
//!
//! Every defect refuses the whole list. Dropping one entry could hide the
//! record that disqualifies a log.

use super::snapshot::{Entry, Snapshot, Verified};
use fields::{Fields, array, positive, text};
use json::{Fault, Value};

// The reviewed schema's exact id is metadata, never a fetch target.
// Its retrieval address is different and must not stand in for this id.
const SCHEMA_ID: &str =
    "https://valid.apple.com/ct/log_list/schema_versions/log_list_schema_v5.json";

pub(in crate::certificate) mod base64;
mod escape;
mod fields;
pub(in crate::certificate) mod json;
mod log;
#[cfg(test)]
pub(in super::super) mod tests;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) enum Refusal {
    Json(Fault),
    Missing,
    /// A field outside the documented set in ADR 240.
    Undocumented,
    Schema,
    Type,
    Version,
    /// Two operators share a name, or a name is empty or unprintable.
    Operator,
    /// A key or log ID is malformed, or the ID is not the key's SHA-256.
    Identity,
    Kind,
    State,
    Time,
    /// A state or transfer dated after the list was fetched.
    Future,
    Interval,
    /// No logs, too many, a repeated key or an unsupported key algorithm.
    Logs,
}

/// The two version numbers that ADR 238 compares between fetches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Revision {
    pub version: u64,
    pub asset_version: u64,
}

#[cfg(any(test, all(feature = "trial-evidence", trial_evidence)))]
impl Revision {
    /// Neither number may fall, even when the other one rises.
    pub fn reaches(self, floor: Self) -> bool {
        self.version >= floor.version && self.asset_version >= floor.asset_version
    }
}

pub(in super::super) struct List {
    pub revision: Revision,
    fetched: u64,
    logs: Vec<(Option<u16>, log::Record)>,
}

impl List {
    pub fn read(bytes: &[u8], fetched: u64) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json::parse(bytes).map_err(Refusal::Json)?)?;
        if text(fields.required("$schema")?)? != SCHEMA_ID {
            return Err(Refusal::Schema);
        }
        let revision = Revision {
            version: version(fields.required("version")?)?,
            asset_version: positive(fields.required("assetVersion")?)
                .map_err(|_| Refusal::Version)?,
        };
        // A second counter that Apple added for lists with tiled logs. The
        // two older numbers still decide which of two lists is newer.
        positive(fields.required("assetVersionV2")?).map_err(|_| Refusal::Version)?;
        let operators = array(fields.required("operators")?)?;
        fields.finish()?;

        let mut names = Vec::new();
        let mut logs = Vec::new();
        for (index, operator) in operators.into_iter().enumerate() {
            let mut fields = Fields::of(operator)?;
            // One organization under two spellings would count as two.
            let name = clean(&text(fields.required("name")?)?)?;
            if names.contains(&name) {
                return Err(Refusal::Operator);
            }
            names.push(name);
            if let Some(contacts) = fields.optional("email") {
                for contact in array(contacts)? {
                    text(contact)?;
                }
            }
            let plain = array(fields.required("logs")?)?;
            let tiled = fields.optional("tiled_logs").map(array).transpose()?;
            fields.finish()?;
            let plain = plain.into_iter().map(|entry| (entry, log::Kind::Plain));
            let tiled = tiled.into_iter().flatten();
            let entries = plain.chain(tiled.map(|entry| (entry, log::Kind::Tiled)));
            let operator = u16::try_from(index).map_err(|_| Refusal::Operator)?;
            for (entry, kind) in entries {
                let record = log::read(entry, kind, fetched, revision.version)?;
                logs.push((record.stable.then_some(operator), record));
            }
        }
        Ok(Self {
            revision,
            fetched,
            logs,
        })
    }

    /// The set repeats its own checks on count, keys and intervals.
    pub fn snapshot(&self, verified: Verified) -> Result<Snapshot, Refusal> {
        let entries: Vec<_> = self
            .logs
            .iter()
            .map(|(operator, record)| Entry {
                spki: &record.spki,
                operator: *operator,
                state: record.state,
                expiry: record.expiry,
            })
            .collect();
        Snapshot::new(&entries, self.fetched, verified).ok_or(Refusal::Logs)
    }
}

/// Apple writes this number as text. Accept one spelling of either type, as
/// the maintenance tool does, so that both compare the same value.
fn version(value: Value) -> Result<u64, Refusal> {
    let number = match value {
        Value::Number(number) => Some(number),
        Value::Text(text) => json::integer(&text),
        _ => None,
    };
    number.filter(|&number| number > 0).ok_or(Refusal::Version)
}

/// Returns the name in a form that ignores case.
fn clean(name: &str) -> Result<String, Refusal> {
    if name.is_empty() || name.trim() != name || name.chars().any(char::is_control) {
        return Err(Refusal::Operator);
    }
    Ok(name.to_lowercase())
}
