//! Full Remote Settings response. The broker supplies the signer file
//! separately. Neither a record nor an unsigned x5u can trigger a request.
use super::super::{PRODUCTION_ROOT, SECURITY_SIGNER, verify};
use super::{Error, Manifest, Result, Value, canonical, field, hash, now_ms, number, text};
use crate::certificate::transparency::list::{base64, json};

#[cfg(test)]
mod tests;

struct Response {
    revision: u64,
    records: Vec<Value>,
    body: Vec<u8>,
    proofs: Vec<[u8; 96]>,
}

impl Manifest {
    pub fn from_changeset(bytes: &[u8], signer_pem: &[u8]) -> Result<Self> {
        let response = Response::parse(bytes)?;
        let set = response.authenticate(signer_pem, PRODUCTION_ROOT, now_ms()?)?;
        set.fresh(now_ms()?)?;
        Ok(set)
    }
}

impl Response {
    fn authenticate(self, signer_pem: &[u8], pin: [u8; 32], now: u64) -> Result<Manifest> {
        let chain = certificates(signer_pem)?;
        let chain = chain.each_ref().map(Vec::as_slice);
        // During key rotation several signatures can accompany one payload.
        // Try the bounded set against the same independent chain and root.
        let mut failure = Error::Signature;
        for proof in self.proofs {
            match verify(&self.body, &proof, chain, SECURITY_SIGNER, pin, now / 1000) {
                Ok(()) => {
                    return Manifest::checked(self.records, self.revision, hash(&self.body), now);
                }
                Err(error) => failure = error,
            }
        }
        Err(failure)
    }

    fn parse(bytes: &[u8]) -> Result<Self> {
        let value = json::parse(bytes).map_err(|_| Error::Unexpected)?;
        let revision = number(&value, "timestamp")?;
        let metadata = field(&value, "metadata").ok_or(Error::Unexpected)?;
        if text(metadata, "bucket")? != "security-state"
            || text(metadata, "id")? != "cert-revocations"
        {
            return Err(Error::Name);
        }
        let Some(Value::Array(entries)) = field(metadata, "signatures") else {
            return Err(Error::Signature);
        };
        // Bound repeat path checks even for a response full of invalid signatures.
        if entries.len() > 4 {
            return Err(Error::Limit);
        }
        let mut proofs = Vec::new();
        for entry in entries {
            if text(entry, "mode")? == "p384ecdsa" {
                proofs.push(decode_signature(text(entry, "signature")?)?);
            }
        }
        if proofs.is_empty() {
            return Err(Error::Signature);
        }
        let Value::Object(fields) = value else {
            return Err(Error::Unexpected);
        };
        let (_, changes) = fields
            .into_iter()
            .find(|(name, _)| name == "changes")
            .ok_or(Error::Unexpected)?;
        let (records, body) = canonical::payload(changes, revision)?;
        Ok(Self {
            revision,
            records,
            body,
            proofs,
        })
    }
}

fn decode_signature(value: &str) -> Result<[u8; 96]> {
    // A fixed-width P-384 signature fills exactly 32 unpadded groups.
    if value.len() != 128
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(Error::Signature);
    }
    base64::decode(&value.replace('-', "+").replace('_', "/"))
        .and_then(|decoded| decoded.try_into().ok())
        .ok_or(Error::Signature)
}

fn certificates(bytes: &[u8]) -> Result<[Vec<u8>; 3]> {
    // Three 64 KiB certificates including base64 and line breaks fit
    // comfortably. Do not ignore a fourth block or an unrelated PEM label.
    if bytes.len() > 288 * 1024 {
        return Err(Error::Limit);
    }
    let mut lines = std::str::from_utf8(bytes)
        .map_err(|_| Error::Certificate)?
        .lines()
        .filter(|line| !line.is_empty());
    let mut chain = [const { Vec::new() }; 3];
    for cert in &mut chain {
        if lines.next() != Some("-----BEGIN CERTIFICATE-----") {
            return Err(Error::Certificate);
        }
        let mut data = String::new();
        loop {
            match lines.next() {
                Some("-----END CERTIFICATE-----") => break,
                Some(line) => data.push_str(line),
                None => return Err(Error::Certificate),
            }
        }
        *cert = base64::decode(&data)
            .filter(|der| !der.is_empty() && der.len() <= u16::MAX as usize)
            .ok_or(Error::Certificate)?;
    }
    if lines.next().is_some() {
        return Err(Error::Certificate);
    }
    Ok(chain)
}
