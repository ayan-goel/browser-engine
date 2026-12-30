//! Clickable and blocking regions shared by every frame version.
use super::{take, text, word};
use crate::{Error, Grammar};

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
    fn validate(&self, width: u16, height: u16, targets: Grammar) -> Result<(), Error> {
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
            .is_some_and(|value| !targets.names_target(value))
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
    targets: Grammar,
    hits: &[HitRegion],
    width: u16,
    height: u16,
) -> Result<Vec<u8>, Error> {
    if hits.len() > targets.hits() {
        return Err(Error::Limit);
    }
    let mut bytes = Vec::new();
    for hit in hits {
        hit.validate(width, height, targets)?;
        let name = hit.target.as_deref().unwrap_or("");
        if bytes.len() + 10 + name.len() > targets.hit_bytes() {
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
    targets: Grammar,
    mut data: &[u8],
    width: u16,
    height: u16,
) -> Result<Vec<HitRegion>, Error> {
    let mut hits = Vec::new();
    while !data.is_empty() {
        if hits.len() == targets.hits() {
            return Err(Error::Limit);
        }
        let left = word(&mut data)?;
        let top = word(&mut data)?;
        let right = word(&mut data)?;
        let bottom = word(&mut data)?;
        let size = usize::from(word(&mut data)?);
        if size > targets.name() {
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
