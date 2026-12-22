#![forbid(unsafe_code)]
use crate::{Band, Counter, Effect, Frame, Packet, Painted, Reason, Ticket, View, Viewport};
use protocol::RasterFrame;

/// The engine's own coordinate ceiling. It also keeps offset sums in range.
pub const MAX_EXTENT: u32 = 1 << 20;

struct Held {
    operation: u64,
    band: Band,
    /// The page's extent at this frame's size.
    height: u32,
    /// Pixels belong to the caller. Only size and links stay here.
    frame: RasterFrame,
}

/// The frames of one page. Bands sit on a fixed grid one viewport tall, so
/// a view touches at most two and at most one raster runs at a time.
pub(crate) struct Surface {
    document: u64,
    packet: Packet,
    viewport: Viewport,
    /// Known only after a frame at this viewport. Later frames must agree.
    height: Option<u32>,
    scroll: u32,
    held: Vec<Held>,
    running: Option<(u64, Band)>,
    renders: Counter,
    halted: bool,
}

pub(crate) enum Arrival {
    /// Valid work that the view no longer needs.
    Obsolete,
    Failed(Reason),
    Ready {
        frame: Frame,
        title: String,
    },
}

impl Surface {
    pub fn new(
        document: u64,
        packet: Packet,
        viewport: Viewport,
        scroll: u32,
        renders: Counter,
    ) -> Self {
        Self {
            document,
            packet,
            viewport,
            height: None,
            scroll,
            held: vec![],
            running: None,
            renders,
            halted: false,
        }
    }

    pub fn document(&self) -> u64 {
        self.document
    }

    pub fn running(&self, ticket: Ticket) -> Option<Band> {
        self.running
            .filter(|(op, _)| (self.document, *op) == (ticket.document, ticket.operation))
            .map(|(_, band)| band)
    }

    pub fn view(&self) -> View {
        View {
            scroll: self.scroll,
            height: self.height.unwrap_or(0),
        }
    }

    fn wants(&self, band: Band) -> bool {
        band.viewport == self.viewport && self.wanted().contains(&Some(band.offset))
    }

    fn wanted(&self) -> [Option<u32>; 2] {
        let size = u32::from(self.viewport.height());
        let first = self.scroll / size * size;
        let second = first + size;
        let visible = second < self.scroll + size && self.height.is_some_and(|h| second < h);
        [Some(first), visible.then_some(second)]
    }

    /// Start the next missing band. The view alone decides what runs, so a
    /// burst of scrolling costs one obsolete raster rather than one each.
    pub fn paint(&mut self) -> Result<Option<Effect>, Reason> {
        if self.halted || self.running.is_some() {
            return Ok(None);
        }
        let missing = |offset: &u32| {
            let held = |h: &Held| h.band.viewport == self.viewport && h.band.offset == *offset;
            !self.held.iter().any(held)
        };
        let Some(offset) = self.wanted().into_iter().flatten().find(missing) else {
            return Ok(None);
        };
        let band = Band {
            offset,
            viewport: self.viewport,
        };
        let Some(operation) = self.renders.allocate() else {
            self.halted = true;
            return Err(Reason::Unavailable);
        };
        self.running = Some((operation, band));
        Ok(Some(Effect::Raster {
            ticket: Ticket {
                document: self.document,
                operation,
            },
            band,
            packet: self.packet.clone(),
        }))
    }

    /// Frames at the old size stay on screen until one at the new size is
    /// ready. Blanking the page on every step of a resize would flash.
    pub fn resize(&mut self, viewport: Viewport) {
        if viewport != self.viewport {
            self.viewport = viewport;
            // Returning to a size before its frames were replaced keeps them.
            // Their extent must come back too, or the rest is never painted.
            let known = self.held.iter().find(|h| h.band.viewport == viewport);
            self.height = known.map(|held| held.height);
            self.clamp();
        }
    }

    #[must_use]
    pub fn scroll_to(&mut self, offset: u32) -> Vec<Effect> {
        self.scroll = offset.min(MAX_EXTENT);
        self.clamp();
        self.prune(false)
    }

    fn clamp(&mut self) {
        if let Some(height) = self.height {
            let limit = height.saturating_sub(self.viewport.height().into());
            self.scroll = self.scroll.min(limit);
        }
    }

    pub fn prune(&mut self, resized: bool) -> Vec<Effect> {
        let mut dropped = vec![];
        let held = std::mem::take(&mut self.held);
        for frame in held {
            let old_size = frame.band.viewport != self.viewport;
            if self.wants(frame.band) || (old_size && !resized) {
                self.held.push(frame);
            } else {
                dropped.push(Effect::Discard {
                    document: self.document,
                    operation: frame.operation,
                });
            }
        }
        dropped
    }

    /// Call only for the running ticket.
    pub fn arrive(&mut self, result: Result<Painted, Reason>) -> Arrival {
        let Some((operation, band)) = self.running.take() else {
            return Arrival::Obsolete;
        };
        if band.viewport != self.viewport {
            return Arrival::Obsolete;
        }
        let mut page = match result {
            Ok(page) => page,
            Err(_) if !self.wants(band) => return Arrival::Obsolete,
            Err(reason) => return self.halt(reason),
        };
        let size = (page.frame.width, page.frame.height);
        let pixels = usize::from(size.0) * usize::from(size.1) * 4;
        // INVARIANT: the first height at a size stands. A renderer that kept
        // changing it could move the view and demand rasters without end.
        if size != (self.viewport.width(), self.viewport.height())
            || page.frame.rgba.len() != pixels
            || page.height > MAX_EXTENT
            || self.height.is_some_and(|height| height != page.height)
        {
            return self.halt(Reason::Renderer);
        }
        self.height = Some(page.height);
        self.clamp();
        if !self.wants(band) {
            return Arrival::Obsolete;
        }
        let rgba = std::mem::take(&mut page.frame.rgba);
        self.held.push(Held {
            operation,
            band,
            height: page.height,
            frame: page.frame,
        });
        Arrival::Ready {
            frame: Frame {
                operation,
                band,
                rgba,
            },
            title: page.title,
        }
    }

    /// A crash usually repeats on the same bytes. Draw nothing more until
    /// the person reloads, rather than starting a child on every scroll.
    fn halt(&mut self, reason: Reason) -> Arrival {
        self.halted = true;
        Arrival::Failed(reason)
    }

    /// An untrusted reference under a point the person actually saw.
    pub fn link(&self, operation: u64, x: u16, y: u16) -> Option<&str> {
        let held = self.held.iter().find(|h| h.operation == operation)?;
        held.frame.hit_test(x, y)
    }
}
