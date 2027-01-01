use super::{PageRequest, VERSION, frame::failure};
use crate::{Error, Grammar, Operation, Phase, References, Resource, wire::read_exact_message};
use std::io::{Read, Write};

pub struct PageScan {
    pub phase: Phase,
    pub request: PageRequest,
}

impl PageScan {
    /// INVARIANT: The one ceiling for a reply of names. Every reader takes
    /// it from here, so none can refuse a list that another one admits.
    pub const MAX_REPLY: usize = super::HEADER + Grammar::Page.name_bytes();

    pub fn write(&self, output: impl Write, id: Operation) -> Result<(), Error> {
        self.preflight()?;
        self.request.write_as(output, id, self.phase as u8)
    }

    pub fn read(input: impl Read, id: Operation, phase: Phase) -> Result<Self, Error> {
        let request = PageRequest::read_as(input, id, phase as u8)?;
        let scan = Self { phase, request };
        scan.preflight()?;
        Ok(scan)
    }

    pub(crate) fn preflight(&self) -> Result<(), Error> {
        // Neither scan ever needs image bytes. Unlike v3, a repeated first
        // scan sees the sheets it asked for, to find those they import.
        self.phase.admits(&self.request.resources, true)?;
        self.request.payload_len().map(|_| ())
    }

    pub fn write_names(
        names: &References,
        mut output: impl Write,
        id: Operation,
        phase: Phase,
    ) -> Result<(), Error> {
        let bytes = names.encode(Grammar::Page)?;
        output.write_all(&id.header(VERSION, phase as u8 + 3, bytes.len()))?;
        output.write_all(&bytes)?;
        Ok(())
    }

    pub fn read_names(
        mut input: impl Read,
        id: Operation,
        phase: Phase,
    ) -> Result<References, Error> {
        let (tag, size) = id.check(VERSION, &mut input)?;
        failure(tag, size, &mut input)?;
        if tag != phase as u8 + 3 {
            return Err(Error::Unauthorized);
        }
        if size > Grammar::Page.name_bytes() {
            return Err(Error::Limit);
        }
        let mut bytes = vec![0; size];
        read_exact_message(input, &mut bytes)?;
        References::decode(Grammar::Page, &bytes)
    }
}

impl Phase {
    pub(crate) fn admits(
        self,
        resources: &std::collections::BTreeMap<String, Resource>,
        repeats: bool,
    ) -> Result<(), Error> {
        let sheets = repeats || self == Phase::Images;
        let allowed = |r: &Resource| sheets && matches!(r, Resource::Sheet(_));
        if resources.values().all(allowed) {
            Ok(())
        } else {
            Err(Error::Unauthorized)
        }
    }
}
