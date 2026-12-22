//! The trusted driver accepts names from one phase before asking the broker.
//! A reply never confers authority to add an unrelated resource to the packet.
use crate::{Discovery, Error, Operation, Phase, RasterRequest, References, Resource};
use resources::MediaType;
use std::collections::{BTreeSet, VecDeque};

pub struct Assembly {
    tab: u64,
    document: u64,
    complete: u8,
    pending: Option<Operation>,
    seen: BTreeSet<String>,
    outstanding: VecDeque<String>,
    packet: RasterRequest,
}

impl Assembly {
    pub fn new(
        tab: u64,
        document: u64,
        width: u16,
        height: u16,
        html: Vec<u8>,
    ) -> Result<Self, Error> {
        Operation::new(tab, document, 1)?;
        let packet = RasterRequest {
            width,
            height,
            html,
            resources: Default::default(),
        };
        packet.payload_len()?;
        Ok(Self {
            tab,
            document,
            packet,
            complete: 0,
            pending: None,
            seen: BTreeSet::new(),
            outstanding: VecDeque::new(),
        })
    }

    pub fn begin(&mut self, phase: Phase) -> Result<(Operation, Discovery), Error> {
        if phase as u8 != self.complete + 1
            || self.pending.is_some()
            || !self.outstanding.is_empty()
        {
            return Err(Error::Unauthorized);
        }
        let id = Operation::new(self.tab, self.document, phase as u64)?;
        self.pending = Some(id);
        // No images exist at either scan boundary. Only the second pass
        // receives linked sheets, bounded by the shared packet ceiling.
        Ok((
            id,
            Discovery {
                phase,
                request: self.packet.clone(),
            },
        ))
    }

    pub fn accept(&mut self, id: Operation, names: References) -> Result<(), Error> {
        if self.pending != Some(id) {
            return Err(Error::Unauthorized);
        }
        if names.names.len() > 64 - self.seen.len() {
            return Err(Error::Limit);
        }
        let mut additions = BTreeSet::new();
        for name in &names.names {
            if !References::eligible(name)
                || self.seen.contains(name)
                || !additions.insert(name.clone())
            {
                return Err(Error::Malformed);
            }
        }
        self.seen.append(&mut additions);
        self.pending = None;
        self.complete += 1;
        self.outstanding = names.names.into();
        Ok(())
    }

    pub fn next_name(&self) -> Option<&str> {
        self.outstanding.front().map(String::as_str)
    }

    pub fn omit(&mut self, name: &str) -> Result<(), Error> {
        if self.next_name() != Some(name) {
            return Err(Error::Unauthorized);
        }
        self.outstanding.pop_front();
        Ok(())
    }

    pub fn attach(&mut self, name: &str, media: MediaType, bytes: Vec<u8>) -> Result<(), Error> {
        if self.next_name() != Some(name) {
            return Err(Error::Unauthorized);
        }
        // Check declared subtype while still available. The raster format
        // intentionally distinguishes just image bytes from stylesheet text.
        let resource = match (self.complete, media) {
            (1, MediaType::Css) if bytes.len() <= 65536 => {
                Resource::Sheet(String::from_utf8(bytes).map_err(|_| Error::Malformed)?)
            }
            (2, MediaType::Png) if bytes.starts_with(b"\x89PNG\r\n\x1a\n") => {
                Resource::Image(bytes)
            }
            (2, MediaType::Jpeg) if bytes.starts_with(&[255, 216, 255]) => Resource::Image(bytes),
            (2, MediaType::Gif) if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") => {
                Resource::Image(bytes)
            }
            _ => return Err(Error::Malformed),
        };
        self.packet.resources.insert(name.into(), resource);
        if let Err(e) = self.packet.payload_len() {
            self.packet.resources.remove(name);
            return Err(e);
        }
        self.omit(name)
    }

    pub fn finish(self) -> Result<RasterRequest, Error> {
        if self.complete != 2 || !self.outstanding.is_empty() {
            return Err(Error::Unauthorized);
        }
        Ok(self.packet)
    }
}
