#![forbid(unsafe_code)]
use crate::Reason;
use protocol::{PageRequest, Phase, Scale, Window};
use resources::{Subresource, Url};
use std::fmt;

/// Identity of one service call. Broker operations count from one within a
/// document. Renderer operations come from the launcher connection, whose
/// numbers rise across every document it draws.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Ticket {
    pub document: u64,
    pub operation: u64,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Viewport {
    width: u16,
    height: u16,
    scale: Scale,
    pub(crate) left: Option<u32>,
}

/// Frame pixels, with the density they are drawn at.
impl Viewport {
    /// The packet's ceiling on each axis, which bounds a frame to 16 MiB.
    pub const MAX: u16 = 2048;

    pub fn new(width: u16, height: u16) -> Option<Self> {
        Self::scaled(width, height, Scale::ONE)
    }

    /// The CSS width must fit a packet as well, since the scans carry it.
    pub fn scaled(width: u16, height: u16, scale: Scale) -> Option<Self> {
        let valid = |n| (1..=Self::MAX).contains(&n);
        let fits = |n| scale.columns(n) <= Self::MAX.into();
        (valid(width) && valid(height) && fits(width) && fits(height)).then_some(Self {
            width,
            height,
            scale,
            left: None,
        })
    }

    /// None selects the original raster format until the first pan.
    pub fn left(self) -> Option<u32> {
        self.left
    }

    pub fn scale(self) -> Scale {
        self.scale
    }

    /// The same page area with one frame pixel per CSS pixel, or none when
    /// that would not be a smaller frame.
    pub(crate) fn lowered(self) -> Option<Self> {
        let less = |n| self.scale.columns(n) as u16;
        (self.scale > Scale::ONE).then(|| Self {
            width: less(self.width),
            height: less(self.height),
            scale: Scale::ONE,
            left: None,
        })
    }

    pub fn width(self) -> u16 {
        self.width
    }

    pub fn height(self) -> u16 {
        self.height
    }
}

/// The part of a page one raster covers: the full width, starting at a
/// vertical offset in frame pixels, as tall as the viewport.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Band {
    pub offset: u32,
    pub viewport: Viewport,
}

impl Band {
    /// What a scan lays out: the page's width without its density.
    pub(crate) fn scan(viewport: Viewport) -> Window {
        Window {
            width: viewport.scale.columns(viewport.width) as u16,
            height: viewport.scale.columns(viewport.height) as u16,
            offset: 0,
        }
    }

    pub(crate) fn window(self) -> Window {
        Window {
            width: self.viewport.width(),
            height: self.viewport.height(),
            offset: self.offset,
        }
    }
}

/// Page bytes on their way to a disposable renderer.
#[derive(Clone, Eq, PartialEq)]
pub struct Packet(pub(crate) PageRequest);

impl Packet {
    pub fn request(&self) -> &PageRequest {
        &self.0
    }

    /// Leave pictures out of every later frame: the large ones first, which
    /// keeps a logo, and then all. False if there are none.
    pub(crate) fn drop_pictures(&mut self) -> bool {
        const LARGE: usize = 64 << 10;
        let resources = &mut self.0.resources;
        let before = resources.len();
        for limit in [LARGE, 0] {
            resources.retain(|_, part| match part {
                protocol::Resource::Image(bytes) => bytes.len() < limit,
                _ => true,
            });
            if resources.len() < before {
                return true;
            }
        }
        false
    }
}

// Page content must stay out of diagnostics, including test failures.
impl fmt::Debug for Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Packet")
            .field("html_len", &self.0.html.len())
            .field("resources", &self.0.resources.len())
            .finish()
    }
}

#[derive(Clone, Eq, PartialEq)]
pub struct Frame {
    /// Names the frame for link activation and for a later discard.
    pub operation: u64,
    pub band: Band,
    pub rgba: Vec<u8>,
}

impl fmt::Debug for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Frame")
            .field("operation", &self.operation)
            .field("band", &self.band)
            .finish_non_exhaustive()
    }
}

/// Scroll and extent are in pixels of the viewport the caller asked for, even
/// when a frame had to be drawn less densely. Both can change once a renderer
/// reports the height, so every published frame repeats them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    pub scroll: u32,
    pub height: u32,
}

/// Work for the caller, to be carried out in order. Renderer calls from all
/// tabs on one connection must be issued in the order they were emitted,
/// because the launcher refuses a number lower than its last.
#[derive(Debug, Eq, PartialEq)]
pub enum Effect {
    /// Start one broker document. Send only the URL's document key.
    Open { ticket: Ticket, url: Url },
    Scan {
        ticket: Ticket,
        phase: Phase,
        packet: Packet,
    },
    /// Run the page's scripts once in the script worker.
    Script {
        ticket: Ticket,
        request: Box<protocol::ScriptRequest>,
    },
    Fetch {
        ticket: Ticket,
        role: Subresource,
        name: String,
        /// Parts of the same kind that follow. They may begin early, and each
        /// one is still asked for in its turn.
        later: Vec<String>,
    },
    Raster {
        ticket: Ticket,
        band: Band,
        packet: Packet,
    },
    /// Install address, title, view and first frame together. No fetch for
    /// this document follows, so its broker lease can end here.
    Commit {
        document: u64,
        url: Url,
        title: String,
        view: View,
        frame: Frame,
    },
    /// Another band of the committed page.
    Show {
        document: u64,
        view: View,
        frame: Frame,
    },
    /// Release a frame that no longer covers the view.
    Discard { document: u64, operation: u64 },
    /// The address and history moved within the committed document.
    Move { document: u64, url: Url, view: View },
    /// One sheet or image was left out. The page continues without it.
    Omit {
        document: u64,
        name: String,
        reason: Reason,
    },
    /// Stop both services for this document and release its frames. Emitted
    /// exactly once per opened document, whether or not work is running.
    Cancel { document: u64 },
    /// The committed page, its scroll and its history are unchanged.
    Fail {
        /// Absent when the address was refused before a document existed.
        document: Option<u64>,
        reason: Reason,
        /// Origin and path only. Absent for text that never parsed.
        destination: Option<String>,
        /// Pass back in [`crate::Event::Retry`]. Valid once.
        retry: Option<u64>,
    },
}

/// A query or fragment can carry private state, so neither is shown for an
/// address that has not been committed.
pub(crate) fn label(url: &Url) -> String {
    let target = url.request_target();
    let path = target.split_once('?').map_or(target, |(path, _)| path);
    format!("{}{path}", url.origin())
}

#[cfg(test)]
#[test]
fn small_pictures_outlast_large_ones() {
    use protocol::{Resource, Window};
    let window = Window {
        width: 1,
        height: 1,
        offset: 0,
    };
    let image = |size| Resource::Image(vec![0; size]);
    let mut packet = Packet(PageRequest {
        window,
        style_blocks: 0,
        html: vec![],
        resources: [
            ("logo".into(), image(4 << 10)),
            ("photo".into(), image(64 << 10)),
            ("sheet".into(), Resource::Sheet("p{}".repeat(1 << 16))),
        ]
        .into(),
    });
    for kept in [&["logo", "sheet"][..], &["sheet"]] {
        assert!(packet.drop_pictures());
        assert_eq!(packet.0.resources.keys().collect::<Vec<_>>(), kept);
    }
    assert!(!packet.drop_pictures());
}
