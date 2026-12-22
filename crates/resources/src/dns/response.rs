use std::collections::BTreeMap;
use std::net::IpAddr;

use super::{A, AAAA, Error, IN, message::Message};

const CNAME: u16 = 5;
// Limit retained owners separately from packet length because compression
// can represent a long name in just two bytes.
const MAX_ANSWERS: u16 = 64;
const MAX_ALIASES: usize = 8;

pub(super) struct Answer {
    pub chain: Vec<String>,
    pub addresses: Vec<IpAddr>,
}

pub(super) fn parse(bytes: &[u8], query: &[u8], host: &str, kind: u16) -> Result<Answer, Error> {
    let mut message = Message::new(bytes)?;
    let count = header(&mut message, query, host, kind)?;
    let mut aliases = BTreeMap::new();
    let mut terminal = None;
    let mut addresses = Vec::new();
    for _ in 0..count {
        let owner = message.name()?;
        let record_type = message.word()?;
        if message.word()? != IN {
            return Err(Error::Unsupported);
        }
        message.take(4)?; // TTL has no effect without a cache.
        let size = usize::from(message.word()?);
        if record_type == CNAME {
            if aliases.len() == MAX_ALIASES {
                return Err(Error::Limit);
            }
            let end = message.position() + size;
            let target = message.name()?;
            if message.position() != end || aliases.insert(owner, target).is_some() {
                return Err(Error::InvalidAnswer);
            }
        } else {
            if record_type != kind || terminal.as_ref().is_some_and(|name| *name != owner) {
                return Err(Error::InvalidAnswer);
            }
            terminal = Some(owner);
            addresses.push(address(kind, message.take(size)?)?);
        }
    }
    if message.position() != bytes.len() {
        return Err(Error::TrailingData);
    }
    let chain = chain(host, aliases, terminal.as_deref())?;
    Ok(Answer { chain, addresses })
}

fn header(message: &mut Message<'_>, query: &[u8], host: &str, kind: u16) -> Result<u16, Error> {
    if message.take(2)? != &query[..2] {
        return Err(Error::Mismatch);
    }
    // Require a successful recursive response with RD echoed and RA set.
    // Only AA may vary. Reject truncation, other opcodes and extensions.
    if message.word()? & !0x0400 != 0x8180 || message.word()? != 1 {
        return Err(Error::Unsupported);
    }
    let count = message.word()?;
    if count > MAX_ANSWERS {
        return Err(Error::Limit);
    }
    if message.word()? != 0 || message.word()? != 0 {
        return Err(Error::Unsupported);
    }
    if message.name()? != host || message.word()? != kind || message.word()? != IN {
        return Err(Error::Mismatch);
    }
    Ok(count)
}

fn address(kind: u16, bytes: &[u8]) -> Result<IpAddr, Error> {
    match kind {
        A => <[u8; 4]>::try_from(bytes).map(IpAddr::from),
        AAAA => <[u8; 16]>::try_from(bytes).map(IpAddr::from),
        _ => return Err(Error::Unsupported),
    }
    .map_err(|_| Error::InvalidAnswer)
}

fn chain(
    host: &str,
    mut aliases: BTreeMap<String, String>,
    terminal: Option<&str>,
) -> Result<Vec<String>, Error> {
    // Consume every edge exactly once regardless of record order. A loop,
    // orphan or incomplete chain must not silently drop part of the reply.
    let mut path = Vec::new();
    let mut current = host.to_owned();
    while let Some(target) = aliases.remove(&current) {
        path.push(current);
        if path.contains(&target) {
            return Err(Error::InvalidAnswer);
        }
        current = target;
    }
    // Without address records only a direct empty answer is complete.
    if !aliases.is_empty() || current != terminal.unwrap_or(host) {
        return Err(Error::InvalidAnswer);
    }
    path.push(current);
    Ok(path)
}
