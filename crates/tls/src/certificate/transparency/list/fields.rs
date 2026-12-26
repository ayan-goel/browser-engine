//! Typed access to one JSON object whose field names are a closed set.

use super::{Refusal, json::Value};

pub(super) struct Fields(Vec<(String, Value)>);

impl Fields {
    pub fn of(value: Value) -> Result<Self, Refusal> {
        match value {
            Value::Object(members) => Ok(Self(members)),
            _ => Err(Refusal::Type),
        }
    }

    pub fn optional(&mut self, name: &str) -> Option<Value> {
        let index = self.0.iter().position(|(known, _)| known == name)?;
        Some(self.0.swap_remove(index).1)
    }

    pub fn required(&mut self, name: &str) -> Result<Value, Refusal> {
        self.optional(name).ok_or(Refusal::Missing)
    }

    /// Checks the type of a documented field that decides nothing here.
    pub fn note(&mut self, name: &str) -> Result<(), Refusal> {
        self.optional(name).map(text).transpose().map(|_| ())
    }

    /// INVARIANT: Call this after taking every documented field. A name that
    /// is left over might change what the others mean, so it is refused.
    pub fn finish(self) -> Result<(), Refusal> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Refusal::Undocumented)
        }
    }
}

pub(super) fn text(value: Value) -> Result<String, Refusal> {
    match value {
        Value::Text(text) => Ok(text),
        _ => Err(Refusal::Type),
    }
}

/// Checks the type of a yes or no that decides nothing here.
pub(super) fn flag(value: Value) -> Result<(), Refusal> {
    match value {
        Value::Flag(_) => Ok(()),
        _ => Err(Refusal::Type),
    }
}

pub(super) fn array(value: Value) -> Result<Vec<Value>, Refusal> {
    match value {
        Value::Array(items) => Ok(items),
        _ => Err(Refusal::Type),
    }
}

pub(super) fn positive(value: Value) -> Result<u64, Refusal> {
    match value {
        Value::Number(number) if number > 0 => Ok(number),
        _ => Err(Refusal::Type),
    }
}
