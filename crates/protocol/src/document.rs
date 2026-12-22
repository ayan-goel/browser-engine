//! Offline host-side handoff between broker receipts and the single-use
//! fixture workers. No content parsing or network capability lives here.
use crate::{Assembly, Discovery, Error, Operation, Phase, RasterFrame, RasterTab, References};
use resources::{Delivery, MediaType, Subresource, Url};
use std::path::Path;

pub struct DocumentLoad {
    assembly: Assembly,
    tab: u64,
    document: u64,
    base: Url,
    sequence: u64,
    role: Option<Subresource>,
}

pub struct PreparedPage {
    address: Url,
    operation: Operation,
    frame: RasterFrame,
}

fn check(
    expected: Operation,
    role: Option<Subresource>,
    base: &Url,
    receipt: &Delivery,
) -> Result<(), Error> {
    // INVARIANT: The broker may follow same-origin redirects. The
    // receiving tab alone assigns the generation, sequence and role.
    if expected.ids() != [receipt.tab, receipt.document, receipt.sequence]
        || receipt.role != role
        || base.origin() != receipt.final_url.origin()
        || receipt.final_url.as_str().contains(['?', '#'])
    {
        return Err(Error::Unauthorized);
    }
    Ok(())
}

impl DocumentLoad {
    pub fn start(
        tab: u64,
        document: u64,
        target: &Url,
        width: u16,
        height: u16,
        receipt: Delivery,
    ) -> Result<Self, Error> {
        let first = Operation::new(tab, document, 1)?;
        if !Delivery::permits_fixture(target) || receipt.media != MediaType::Html {
            return Err(Error::Unauthorized);
        }
        check(first, None, target, &receipt)?;
        Ok(Self {
            assembly: Assembly::new(tab, document, width, height, receipt.body)?,
            tab,
            document,
            base: receipt.final_url,
            sequence: 2,
            role: None,
        })
    }

    pub fn begin(&mut self, phase: Phase) -> Result<(Operation, Discovery), Error> {
        let next = self.assembly.begin(phase)?;
        self.role = Some(match phase {
            Phase::Sheets => Subresource::Style,
            Phase::Images => Subresource::Image,
        });
        Ok(next)
    }

    pub fn accept(&mut self, id: Operation, names: References) -> Result<(), Error> {
        self.assembly.accept(id, names)
    }

    pub fn next_name(&self) -> Option<&str> {
        self.assembly.next_name()
    }

    pub fn expected(&self) -> Result<(Operation, Subresource), Error> {
        self.next_name().ok_or(Error::Unauthorized)?;
        Ok((
            Operation::new(self.tab, self.document, self.sequence)?,
            self.role.ok_or(Error::Unauthorized)?,
        ))
    }

    pub fn attach(&mut self, receipt: Delivery) -> Result<(), Error> {
        let (id, role) = self.expected()?;
        check(id, Some(role), &self.base, &receipt)?;
        let name = self.next_name().ok_or(Error::Unauthorized)?.to_owned();
        self.assembly.attach(&name, receipt.media, receipt.body)?;
        // At most 64 resources can advance this counter. Keep the document
        // base intact even when an individual resource was redirected.
        self.sequence += 1;
        Ok(())
    }

    /// Only a matched broker 404 may be converted to a missing resource.
    /// Timeouts and cancellation must drop the entire load.
    pub fn missing(&mut self, id: Operation, role: Subresource) -> Result<(), Error> {
        if self.expected()? != (id, role) {
            return Err(Error::Unauthorized);
        }
        let name = self.next_name().ok_or(Error::Unauthorized)?.to_owned();
        self.assembly.omit(&name)?;
        self.sequence += 1;
        Ok(())
    }

    /// Run off-main with the trusted fixture executable. A fresh child and
    /// validated frame are required before the address can be published.
    pub fn paint(self, worker: &Path) -> Result<PreparedPage, Error> {
        let request = self.assembly.finish()?;
        let operation = Operation::new(self.tab, self.document, 3)?;
        let mut tab = RasterTab::new(self.tab, worker)?;
        tab.start(operation, request)?;
        tab.finish(operation)?;
        Ok(PreparedPage {
            address: self.base,
            operation,
            frame: tab.into_frame()?,
        })
    }
}

impl PreparedPage {
    /// The owner supplies its still-current raster ticket at delivery,
    /// after the background worker has exited. Discard both outputs together.
    pub fn commit(self, current: Operation) -> Result<(Url, RasterFrame), Error> {
        if current != self.operation {
            return Err(Error::Unauthorized);
        }
        Ok((self.address, self.frame))
    }
}
