use crate::{
    Error, Operation, RasterRequest, exchange::Exchange, raster::resource_name,
    wire::read_exact_message,
};
use std::io::{Read, Write};
use std::process::{ChildStdin, ChildStdout};

const VERSION: u8 = 3;
const MAX_NAMES: usize = 64;
const MAX_NAME: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    Sheets = 1,
    Images = 2,
}

pub struct Discovery {
    pub request: RasterRequest,
    pub phase: Phase,
}

impl Discovery {
    pub fn write(&self, output: impl Write, id: Operation) -> Result<(), Error> {
        // A serialized scan carries the same phase restrictions as a
        // supervised pipe exchange, even outside the process supervisor.
        self.preflight()?;
        self.request.write_as(output, id, VERSION, self.phase as u8)
    }

    pub fn read(input: impl Read, id: Operation, phase: Phase) -> Result<Self, Error> {
        let request = RasterRequest::read_as(input, id, VERSION, phase as u8)?;
        let scan = Self { request, phase };
        scan.preflight()?;
        Ok(scan)
    }
}

impl Exchange for Discovery {
    type Output = References;
    fn mode(&self) -> Option<&'static str> {
        Some(match self.phase {
            Phase::Sheets => "--sheets",
            Phase::Images => "--images",
        })
    }

    fn preflight(&self) -> Result<(), Error> {
        self.request.payload_len()?;
        // The first pass has no resource authority. The second needs CSS
        // to evaluate display, but it never needs encoded image bytes.
        self.phase.admits(&self.request.resources)
    }

    fn exchange(
        self,
        input: ChildStdin,
        output: ChildStdout,
        id: Operation,
    ) -> Result<References, Error> {
        self.write(input, id)?;
        References::read(output, id, self.phase)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct References {
    pub names: Vec<String>,
}

impl References {
    pub(crate) const MAX_BYTES: usize = (2 + MAX_NAME) * MAX_NAMES;

    pub fn eligible(name: &str) -> bool {
        name.len() <= MAX_NAME && resource_name(name)
    }

    /// Whether another name would exceed what one document may ask for.
    pub fn full(&self) -> bool {
        self.names.len() >= MAX_NAMES
    }

    pub fn add(&mut self, name: &str) -> Result<(), Error> {
        if !Self::eligible(name) || self.names.iter().any(|n| n == name) {
            return Err(Error::Malformed);
        }
        if self.full() {
            return Err(Error::Limit);
        }
        self.names.push(name.to_owned());
        Ok(())
    }

    pub(crate) fn encode(&self) -> Result<Vec<u8>, Error> {
        let mut bytes = Vec::new();
        if self.names.len() > MAX_NAMES {
            return Err(Error::Limit);
        }
        for name in &self.names {
            if !Self::eligible(name) {
                return Err(Error::Malformed);
            }
            bytes.extend((name.len() as u16).to_le_bytes());
            bytes.extend(name.as_bytes());
        }
        Ok(bytes)
    }

    pub fn write(&self, mut output: impl Write, id: Operation, phase: Phase) -> Result<(), Error> {
        let bytes = self.encode()?;
        output.write_all(&id.header(VERSION, phase as u8 + 2, bytes.len()))?;
        output.write_all(&bytes)?;
        Ok(())
    }

    pub fn read(mut input: impl Read, id: Operation, phase: Phase) -> Result<Self, Error> {
        let (tag, n) = id.check(VERSION, &mut input)?;
        // Never reinterpret a renderer's image claims as permission to read
        // a stylesheet. Even a well-formed name requires broker approval.
        if tag != phase as u8 + 2 {
            return Err(Error::Unauthorized);
        }
        if n > Self::MAX_BYTES {
            return Err(Error::Limit);
        }
        let mut bytes = vec![0; n];
        read_exact_message(input, &mut bytes)?;
        Self::decode(&bytes)
    }

    pub(crate) fn decode(mut rest: &[u8]) -> Result<Self, Error> {
        let mut result = Self::default();
        while !rest.is_empty() {
            let (raw, tail) = rest.split_first_chunk().ok_or(Error::Malformed)?;
            rest = tail;
            let len = u16::from_le_bytes(*raw);
            let name = rest.split_off(..usize::from(len)).ok_or(Error::Malformed)?;
            result.add(std::str::from_utf8(name).map_err(|_| Error::Malformed)?)?;
        }
        Ok(result)
    }
}
