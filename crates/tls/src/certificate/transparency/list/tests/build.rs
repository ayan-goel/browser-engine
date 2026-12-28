//! Writes synthetic lists. It shares no code with the reader.
use ring::digest::{SHA256, digest};

pub(in crate::certificate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for group in bytes.chunks(3) {
        let mut bits = [0; 4];
        bits[1..=group.len()].copy_from_slice(group);
        let bits = u32::from_be_bytes(bits);
        for index in 0..4 {
            if index > group.len() {
                out.push('=');
            } else {
                let digit = bits >> (18 - 6 * index) & 63;
                out.push(char::from(ALPHABET[digit as usize]));
            }
        }
    }
    out
}

/// `extra` starts with a comma when it is not empty.
pub(in crate::certificate) fn log(spki: &[u8], state: &str, extra: &str) -> String {
    format!(
        r#"{{"log_id":"{}","key":"{}","url":"https:\/\/log.invalid\/","mmd":86400,"state":{state}{extra}}}"#,
        base64(digest(&SHA256, spki).as_ref()),
        base64(spki),
    )
}

pub(in crate::certificate) fn usable(spki: &[u8]) -> String {
    log(
        spki,
        r#"{"usable":{"version":"42","timestamp":"2025-06-01T00:00:00Z"}}"#,
        "",
    )
}

pub(in crate::certificate) fn operator(name: &str, logs: &[String]) -> String {
    format!(
        r#"{{"name":"{name}","email":["ct@log.invalid"],"logs":[{}]}}"#,
        logs.join(",")
    )
}

pub(in crate::certificate) fn document(operators: &[String]) -> String {
    format!(
        r#"{{"$schema":"https://valid.apple.com/ct/log_list/schema_versions/log_list_schema_v5.json","version":"525","assetVersion":33,"assetVersionV2":99,"operators":[{}]}}"#,
        operators.join(",")
    )
}
