//! The trusted driver accepts names from one phase before asking the broker.
//! A reply never confers authority to add an unrelated resource to the packet.
use crate::{
    Discovery, Error, Grammar, Operation, PageRequest, PageScan, Phase, RasterRequest, References,
    Window,
};
use resources::MediaType;

mod manifest;
use manifest::Manifest;

/// A fixture document in the v2 and v3 formats with fixed operations.
pub struct Assembly {
    manifest: Manifest,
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
        let manifest = Manifest::new(Grammar::Fixture, tab, document)?;
        let packet = RasterRequest {
            width,
            height,
            html,
            resources: Default::default(),
        };
        packet.payload_len()?;
        Ok(Self { manifest, packet })
    }

    pub fn begin(&mut self, phase: Phase) -> Result<(Operation, Discovery), Error> {
        let id = self.manifest.operation(phase as u64)?;
        self.manifest.begin(phase, id)?;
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
        self.manifest.accept(id, names)
    }

    pub fn next_name(&self) -> Option<&str> {
        self.manifest.next_name()
    }

    pub fn omit(&mut self, name: &str) -> Result<(), Error> {
        self.manifest.omit(name)
    }

    pub fn attach(&mut self, name: &str, media: MediaType, bytes: Vec<u8>) -> Result<(), Error> {
        let resource = self.manifest.admit(name, media, bytes)?;
        self.packet.resources.insert(name.into(), resource);
        if let Err(e) = self.packet.payload_len() {
            self.packet.resources.remove(name);
            return Err(e);
        }
        self.manifest.omit(name)
    }

    pub fn finish(self) -> Result<RasterRequest, Error> {
        self.manifest.finish()?;
        Ok(self.packet)
    }
}

/// A general page in the v4 format. The coordinator numbers every operation
/// itself, because one launcher serves several documents.
pub struct PageAssembly {
    manifest: Manifest,
    packet: PageRequest,
}

impl PageAssembly {
    pub fn new(tab: u64, document: u64, window: Window, html: Vec<u8>) -> Result<Self, Error> {
        Self::with_style_blocks(tab, document, window, html, 0)
    }

    /// Capture broker policy once so scans and later windows agree.
    pub fn with_style_blocks(
        tab: u64,
        document: u64,
        window: Window,
        html: Vec<u8>,
        style_blocks: u8,
    ) -> Result<Self, Error> {
        let manifest = Manifest::new(Grammar::Page, tab, document)?;
        let packet = PageRequest {
            window,
            style_blocks,
            html,
            resources: Default::default(),
        };
        packet.payload_len()?;
        Ok(Self { manifest, packet })
    }

    /// Whether the sheets may be scanned once more for ones they import.
    pub fn can_repeat(&self) -> bool {
        self.manifest.can_repeat()
    }

    pub fn begin(&mut self, phase: Phase, id: Operation) -> Result<PageScan, Error> {
        self.manifest.begin(phase, id)?;
        Ok(PageScan {
            phase,
            request: self.packet.clone(),
        })
    }

    pub fn accept(&mut self, id: Operation, names: References) -> Result<(), Error> {
        self.manifest.accept(id, names)
    }

    pub fn next_name(&self) -> Option<&str> {
        self.manifest.next_name()
    }

    /// Only an announcement. Each of them is admitted in its own turn.
    pub fn later_names(&self, count: usize) -> Vec<String> {
        self.manifest.later_names(count)
    }

    pub fn omit(&mut self, name: &str) -> Result<(), Error> {
        self.manifest.omit(name)
    }

    /// A refused resource stays outstanding. Omit it to carry on without it.
    pub fn attach(&mut self, name: &str, media: MediaType, bytes: Vec<u8>) -> Result<(), Error> {
        let resource = self.manifest.admit(name, media, bytes)?;
        self.packet.resources.insert(name.into(), resource);
        if let Err(e) = self.packet.payload_len() {
            self.packet.resources.remove(name);
            return Err(e);
        }
        self.manifest.omit(name)
    }

    pub fn finish(self) -> Result<PageRequest, Error> {
        self.manifest.finish()?;
        Ok(self.packet)
    }
}
