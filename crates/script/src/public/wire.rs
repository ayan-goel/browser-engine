//! A single opening over private pipes. A header can confirm an expected
//! operation, but only the future launch owner can authenticate a peer.
use super::document::Prepared;
use resources::{broker::InlineScripts, page};
use std::io::Read;

pub const HEADER: usize = 40;
const OPEN: u64 = 1;

#[derive(Clone, Copy)]
pub struct View {
    tab: u64,
    document: u64,
    width: u16,
    height: u16,
    scale: u8,
}

impl View {
    pub fn new(tab: u64, document: u64, width: u16, height: u16, scale: u8) -> Option<Self> {
        // Match the existing 16 MiB RGBA ceiling before any frame allocation.
        (tab != 0
            && document != 0
            && (1..=2048).contains(&width)
            && (1..=2048).contains(&height)
            && (1..=3).contains(&scale))
        .then_some(Self {
            tab,
            document,
            width,
            height,
            scale,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Binding {
    view: View,
    blocks: u8,
    length: u32,
}

impl Binding {
    pub fn new(view: View, blocks: u8, length: usize) -> Option<Self> {
        if blocks & !3 != 0 || !(1..=page::HTML).contains(&length) {
            return None;
        }
        Some(Self {
            view,
            blocks,
            length: length as u32,
        })
    }

    // Only test owners launch the standalone worker. Expose numbers
    // from the accepted binding, never a document or a path.
    #[cfg(test)]
    pub fn launch_fields(self) -> [u64; 7] {
        let view = self.view;
        [
            view.tab,
            view.document,
            view.width.into(),
            view.height.into(),
            view.scale.into(),
            self.blocks.into(),
            self.length.into(),
        ]
    }

    pub fn ready(self) -> [u8; HEADER] {
        self.header(b"BJR1")
    }

    pub fn opening(self) -> [u8; HEADER] {
        self.header(b"BJO1")
    }

    pub fn dimensions(self) -> (u16, u16, u8) {
        (self.view.width, self.view.height, self.view.scale)
    }

    pub fn pixel_bytes(self) -> usize {
        let (width, height, _) = self.dimensions();
        usize::from(width) * usize::from(height) * 4
    }

    pub fn frame_header(self) -> [u8; HEADER] {
        // The view fixes the exact reply size. Never let a child select
        // the allocation by reporting an arbitrary number of bytes.
        let mut header = self.header(b"BJF1");
        header[28..32].copy_from_slice(&(self.pixel_bytes() as u32).to_le_bytes());
        header
    }

    fn header(self, tag: &[u8; 4]) -> [u8; HEADER] {
        let mut bytes = [0; HEADER];
        bytes[..4].copy_from_slice(tag);
        bytes[4..12].copy_from_slice(&self.view.tab.to_le_bytes());
        bytes[12..20].copy_from_slice(&self.view.document.to_le_bytes());
        bytes[20..28].copy_from_slice(&OPEN.to_le_bytes());
        bytes[28..32].copy_from_slice(&self.length.to_le_bytes());
        bytes[32..34].copy_from_slice(&self.view.width.to_le_bytes());
        bytes[34..36].copy_from_slice(&self.view.height.to_le_bytes());
        bytes[36] = self.view.scale;
        bytes[37] = self.blocks;
        bytes
    }

    pub fn receive(self, mut input: impl Read) -> Option<Prepared> {
        let mut header = [0; HEADER];
        input.read_exact(&mut header).ok()?;
        // INVARIANT: the launcher supplied this binding separately. Reject
        // any change in identity, view or restrictions before reading HTML.
        if header != self.opening() {
            return None;
        }
        let mut bytes = vec![0; self.length as usize];
        input.read_exact(&mut bytes).ok()?;
        // The writer must close the one-shot request. A valid prefix
        // cannot smuggle a second document into this operation.
        if input.read(&mut [0]).ok()? != 0 {
            return None;
        }
        Prepared::read(&bytes, InlineScripts::Candidate, self.blocks)
    }
}
