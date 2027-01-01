use crate::{
    Error, Grammar, Operation, RasterRequest, exchange::Exchange, wire::read_exact_message,
};
use std::io::{Read, Write};
use std::process::{ChildStdin, ChildStdout};

const VERSION: u8 = 3;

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
        self.phase.admits(&self.request.resources, false)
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
    /// Whether another name would exceed what one document may ask for.
    pub fn full(&self, grammar: Grammar) -> bool {
        self.names.len() >= grammar.names()
    }

    pub fn add(&mut self, grammar: Grammar, name: &str) -> Result<(), Error> {
        if !grammar.names_resource(name) || self.names.iter().any(|n| n == name) {
            return Err(Error::Malformed);
        }
        if self.full(grammar) {
            return Err(Error::Limit);
        }
        self.names.push(name.to_owned());
        Ok(())
    }

    pub(crate) fn encode(&self, grammar: Grammar) -> Result<Vec<u8>, Error> {
        let mut bytes = Vec::new();
        if self.names.len() > grammar.names() {
            return Err(Error::Limit);
        }
        for name in &self.names {
            if !grammar.names_resource(name) {
                return Err(Error::Malformed);
            }
            bytes.extend((name.len() as u16).to_le_bytes());
            bytes.extend(name.as_bytes());
        }
        Ok(bytes)
    }

    pub fn write(&self, mut output: impl Write, id: Operation, phase: Phase) -> Result<(), Error> {
        let bytes = self.encode(Grammar::Fixture)?;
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
        if n > Grammar::Fixture.name_bytes() {
            return Err(Error::Limit);
        }
        let mut bytes = vec![0; n];
        read_exact_message(input, &mut bytes)?;
        Self::decode(Grammar::Fixture, &bytes)
    }

    pub(crate) fn decode(grammar: Grammar, mut rest: &[u8]) -> Result<Self, Error> {
        let mut result = Self::default();
        while !rest.is_empty() {
            let (raw, tail) = rest.split_first_chunk().ok_or(Error::Malformed)?;
            rest = tail;
            let len = u16::from_le_bytes(*raw);
            let name = rest.split_off(..usize::from(len)).ok_or(Error::Malformed)?;
            result.add(
                grammar,
                std::str::from_utf8(name).map_err(|_| Error::Malformed)?,
            )?;
        }
        Ok(result)
    }
}
