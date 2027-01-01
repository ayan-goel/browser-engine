use super::contract::Contract;
use super::{Error, Subresource};
use std::io::{Read, Write};

/// As many parts as one page may name (`protocol::Grammar`).
pub(super) const ATTEMPTS: u64 = 128;
pub(super) const URL_LIMIT: usize = 8192;
/// Names of later parts that one request may carry. With its own that makes
/// six transfers, as many as browsers open to one site over HTTP/1.1.
pub const AHEAD: usize = 5;

#[derive(Clone, Copy)]
pub(super) struct Id {
    pub contract: Contract,
    pub tab: u64,
    pub document: u64,
    pub sequence: u64,
}

impl Id {
    pub fn first(contract: Contract, tab: u64, document: u64) -> Result<Self, Error> {
        if tab == 0 || document == 0 {
            return Err(Error::Stale);
        }
        Ok(Self {
            contract,
            tab,
            document,
            sequence: 1,
        })
    }

    pub fn next(self) -> Result<Self, Error> {
        // Count refusals too. Otherwise an endless series of failed lookups
        // could keep one generation active without consuming its byte budget.
        if self.sequence > ATTEMPTS {
            return Err(Error::Limit);
        }
        Ok(Self {
            sequence: self.sequence + 1,
            ..self
        })
    }

    pub(super) fn header(self, tag: u8, length: usize) -> [u8; 32] {
        let mut bytes = [0; 32];
        bytes[..3].copy_from_slice(self.contract.version());
        bytes[3] = tag;
        bytes[4..12].copy_from_slice(&self.tab.to_le_bytes());
        bytes[12..20].copy_from_slice(&self.document.to_le_bytes());
        bytes[20..28].copy_from_slice(&self.sequence.to_le_bytes());
        bytes[28..].copy_from_slice(&(length as u32).to_le_bytes());
        bytes
    }

    pub(super) fn read_header(self, input: &mut impl Read) -> Result<(u8, usize), Error> {
        let mut header = [0; 32];
        input.read_exact(&mut header)?;
        if &header[..3] != self.contract.version() {
            return Err(Error::Malformed);
        }
        // INVARIANT: Only the dedicated pipe identifies the sender. Compare
        // the locally expected operation before trusting any payload length.
        if header[4..28] != self.header(0, 0)[4..28] {
            return Err(Error::Stale);
        }
        Ok((
            header[3],
            u32::from_le_bytes(header[28..].try_into().unwrap()) as usize,
        ))
    }

    fn check_request(self, kind: Option<Subresource>, text: &str) -> Result<(), Error> {
        if (self.sequence == 1) != kind.is_none() {
            return Err(Error::Malformed);
        }
        // INVARIANT: The first name alone is what this request asks for. The
        // others only say what will follow, so they are held to one total.
        let cap = if kind.is_none() {
            URL_LIMIT
        } else {
            self.contract.reference()
        };
        let mut names = text.split('\n');
        let fits = names
            .next()
            .is_some_and(|name| (1..=cap).contains(&name.len()));
        if !fits || text.len() > URL_LIMIT {
            return Err(Error::Limit);
        }
        let later = names.count();
        if later > 0 && (kind.is_none() || self.contract != Contract::Public || later > AHEAD) {
            return Err(Error::Malformed);
        }
        Ok(())
    }

    pub fn write_request(
        self,
        mut out: impl Write,
        kind: Option<Subresource>,
        name: &str,
    ) -> Result<(), Error> {
        self.check_request(kind, name)?;
        let tag = match kind {
            None => 1,
            Some(Subresource::Style) => 2,
            Some(Subresource::Image) => 3,
            Some(Subresource::Script) => 4,
            Some(Subresource::Code) => 5,
            Some(Subresource::Data) => 6,
        };
        if tag > 3 && self.contract != Contract::Public {
            return Err(Error::Malformed);
        }
        out.write_all(&self.header(tag, name.len()))?;
        out.write_all(name.as_bytes())?;
        out.flush()?;
        Ok(())
    }

    pub fn read_request(
        self,
        mut input: impl Read,
    ) -> Result<(Option<Subresource>, String), Error> {
        let (tag, length) = self.read_header(&mut input)?;
        let kind = match tag {
            1 => None,
            2 => Some(Subresource::Style),
            3 => Some(Subresource::Image),
            4 if self.contract == Contract::Public => Some(Subresource::Script),
            5 if self.contract == Contract::Public => Some(Subresource::Code),
            6 if self.contract == Contract::Public => Some(Subresource::Data),
            _ => return Err(Error::Malformed),
        };
        // Bound the allocation before the text can be checked.
        if length > URL_LIMIT {
            return Err(Error::Limit);
        }
        let mut bytes = vec![0; length];
        input.read_exact(&mut bytes)?;
        let text = String::from_utf8(bytes).map_err(|_| Error::Malformed)?;
        self.check_request(kind, &text)?;
        Ok((kind, text))
    }
}
