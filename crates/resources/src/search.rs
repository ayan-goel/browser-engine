//! The renderer can propose a field. Only the trusted caller supplies text.
use crate::{Get, Url};
use std::fmt::Write;

pub struct Search {
    action: Url,
    field: String,
}

impl Search {
    pub const MAX_BYTES: usize = 512;

    /// Keep the name set small enough that credential and payment keys
    /// cannot turn into successful controls, even in a forged frame.
    pub fn new(base: &Url, action: &str, field: &str) -> Option<Self> {
        if !matches!(
            field,
            "q" | "s"
                | "query"
                | "search"
                | "term"
                | "keyword"
                | "keywords"
                | "filter"
                | "word"
                | "title"
        ) {
            return None;
        }
        Get::public_document(base.clone()).ok()?;
        let action = base.join_web(action).ok()?;
        Get::public_document(action.clone()).ok()?;
        Some(Self {
            action,
            field: field.into(),
        })
    }

    pub fn recipient(&self) -> String {
        self.action.origin().to_string()
    }

    /// Replace the complete query. Otherwise page-supplied pairs or a
    /// previous search could travel with the text the person approved.
    pub fn destination(&self, text: &str) -> Option<Url> {
        // Bound encoded growth to three bytes per UTF-8 byte before
        // applying the ordinary URL limit to the complete destination.
        if text.len() > Self::MAX_BYTES
            || text.trim().is_empty()
            || text.chars().any(char::is_control)
        {
            return None;
        }
        let mut query = format!("?{}=", self.field);
        for b in text.bytes() {
            match b {
                b' ' => query.push('+'),
                b'*' | b'.' | b'-' | b'_' => query.push(char::from(b)),
                _ if b.is_ascii_alphanumeric() => query.push(char::from(b)),
                _ => write!(query, "%{b:02X}").ok()?,
            }
        }
        self.action.join(&query).ok()
    }
}
