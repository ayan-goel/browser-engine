//! Clickable and blocking regions shared by every frame version.
use super::{MAX_NAME, local_target, resource_name, take, text, word};
use crate::Error;

pub(crate) const MAX_HITS: usize = 1024;
pub(crate) const MAX_HIT_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy)]
pub(crate) enum Targets {
    Fixture,
    Page,
}

impl Targets {
    pub(crate) fn accepts(self, value: &str) -> bool {
        if local_target(value) {
            return true;
        }
        if matches!(self, Self::Fixture) || value.len() > MAX_NAME {
            return false;
        }
        if crate::search_target(value).is_some() {
            return true;
        }
        // INVARIANT: This filters wire syntax only. Never call a resolver
        // here. The session parses the selected link on a real click and
        // the broker independently applies all public destination checks.
        let (before, fragment) = value.split_once('#').unwrap_or((value, ""));
        if !fragment.bytes().all(super::segment) {
            return false;
        }
        if let Some((scheme, rest)) = before.split_once("://") {
            let authority = rest.split(['/', '?']).next().unwrap_or("");
            return scheme.eq_ignore_ascii_case("https")
                && !authority.is_empty()
                && authority
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-:".contains(&b))
                && rest.bytes().all(|b| b.is_ascii_graphic() && b != b'\\');
        }
        // Accept named parameters while leaving relative paths, network
        // paths and fragments subject to the existing local grammar.
        before
            .split_once('?')
            .is_some_and(|(_, query)| query.contains('='))
            && resource_name(before)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HitRegion {
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    /// An inert foreground item still blocks hits on earlier items.
    pub target: Option<String>,
}

impl HitRegion {
    fn validate(&self, width: u16, height: u16, targets: Targets) -> Result<(), Error> {
        if self.left >= self.right
            || self.right > width
            || self.top >= self.bottom
            || self.bottom > height
        {
            return Err(Error::Limit);
        }
        if self
            .target
            .as_deref()
            .is_some_and(|value| !targets.accepts(value))
        {
            return Err(Error::Malformed);
        }
        Ok(())
    }
}

pub(crate) fn test(hits: &[HitRegion], x: u16, y: u16) -> Option<&str> {
    hits.iter()
        .rev()
        .find(|r| (r.left..r.right).contains(&x) && (r.top..r.bottom).contains(&y))
        .and_then(|r| r.target.as_deref())
}

pub(crate) fn encode(
    targets: Targets,
    hits: &[HitRegion],
    width: u16,
    height: u16,
) -> Result<Vec<u8>, Error> {
    if hits.len() > MAX_HITS {
        return Err(Error::Limit);
    }
    let mut bytes = Vec::new();
    for hit in hits {
        hit.validate(width, height, targets)?;
        let name = hit.target.as_deref().unwrap_or("");
        if bytes.len() + 10 + name.len() > MAX_HIT_BYTES {
            return Err(Error::Limit);
        }
        for n in [hit.left, hit.top, hit.right, hit.bottom, name.len() as u16] {
            bytes.extend(n.to_le_bytes());
        }
        bytes.extend(name.as_bytes());
    }
    Ok(bytes)
}

pub(crate) fn decode(
    targets: Targets,
    mut data: &[u8],
    width: u16,
    height: u16,
) -> Result<Vec<HitRegion>, Error> {
    let mut hits = Vec::new();
    while !data.is_empty() {
        if hits.len() == MAX_HITS {
            return Err(Error::Limit);
        }
        let left = word(&mut data)?;
        let top = word(&mut data)?;
        let right = word(&mut data)?;
        let bottom = word(&mut data)?;
        let size = usize::from(word(&mut data)?);
        if size > MAX_NAME {
            return Err(Error::Limit);
        }
        let name = text(take(&mut data, size)?)?;
        let hit = HitRegion {
            left,
            top,
            right,
            bottom,
            target: (!name.is_empty()).then(|| name.to_owned()),
        };
        hit.validate(width, height, targets)?;
        hits.push(hit);
    }
    Ok(hits)
}
