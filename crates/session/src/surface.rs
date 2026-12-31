#![forbid(unsafe_code)]
mod density;
use crate::{Band, Counter, Effect, Frame, Packet, Painted, Reason, Scale, Ticket, Viewport};
pub(crate) use density::rows;

/// The engine's own coordinate ceiling. It also keeps offset sums in range.
pub const MAX_EXTENT: u32 = 1 << 20;

struct Held {
    operation: u64,
    band: Band,
    /// Pixels belong to the caller. Only size and links stay here.
    frame: Painted,
}

/// The frames of one page. Bands sit on a fixed grid one viewport tall, so
/// a view touches at most two and at most one raster runs at a time.
pub(crate) struct Surface {
    document: u64,
    packet: Packet,
    viewport: Viewport,
    /// Known only after a frame at this viewport. Later frames must agree.
    height: Option<u32>,
    right: Option<u32>,
    title: Option<String>,
    scroll: u32,
    held: Vec<Held>,
    /// Frames from before the page itself changed. They stay on screen until
    /// the first new one, and nothing in them can be pressed.
    stale: Vec<Held>,
    running: Option<(u64, Band)>,
    renders: Counter,
    halted: bool,
    /// The density the caller works in. Frames can be drawn at a lower one.
    asked: Scale,
    /// INVARIANT: Set once and never cleared, so a page that does not fit at
    /// full density costs one more raster and cannot go back and forth.
    lowered: bool,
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
            right: None,
            title: None,
            scroll,
            held: vec![],
            stale: vec![],
            running: None,
            renders,
            halted: false,
            asked: viewport.scale(),
            lowered: false,
        }
    }

    pub fn document(&self) -> u64 {
        self.document
    }

    /// Whether the page can be drawn again later. One that failed would fail
    /// again, and an answer still on its way belongs to this visit only.
    pub fn settled(&self) -> bool {
        !self.halted && self.running.is_none()
    }

    /// Bytes that drawing this page again needs.
    pub fn bytes(&self) -> usize {
        let request = self.packet.request();
        let parts = request.resources.values().map(|part| match part {
            protocol::Resource::Sheet(css) => css.len(),
            protocol::Resource::Image(bytes) => bytes.len(),
        });
        request.html.len() + parts.sum::<usize>()
    }

    /// Let go of every frame once another page covers this one.
    pub fn rest(&mut self) -> Vec<Effect> {
        let document = self.document;
        let held = self.stale.drain(..).chain(self.held.drain(..));
        held.map(|frame| Effect::Discard {
            document,
            operation: frame.operation,
        })
        .collect()
    }

    /// Change one section in the copy of the page that later frames use.
    pub fn toggle(&mut self, place: usize) -> bool {
        // An answer on its way would describe the page as it was.
        if self.halted
            || self.running.is_some()
            || !protocol::toggle_section(&mut self.packet.0.html, place)
        {
            return false;
        }
        self.stale.append(&mut self.held);
        (self.height, self.right) = (None, None);
        true
    }

    pub fn running(&self, ticket: Ticket) -> Option<Band> {
        self.running
            .filter(|(op, _)| (self.document, *op) == (ticket.document, ticket.operation))
            .map(|(_, band)| band)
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
        // Reuse the document and its policy. Only the window changes.
        self.packet.0.window = band.window();
        Ok(Some(Effect::Raster {
            ticket: Ticket {
                document: self.document,
                operation,
            },
            band,
            packet: self.packet.clone(),
        }))
    }

    #[must_use]
    pub fn scroll_to(&mut self, offset: u32) -> Vec<Effect> {
        self.scroll = rows(offset, self.asked, self.viewport.scale());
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
        if resized && !self.held.is_empty() {
            dropped.extend(self.stale.drain(..).map(|frame| Effect::Discard {
                document: self.document,
                operation: frame.operation,
            }));
        }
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
        // A stale band cannot set the current extent or halt this view.
        if !self.wants(band) {
            return Arrival::Obsolete;
        }
        let mut page = match result {
            Ok(page) => page,
            Err(reason) => return self.lower_or_halt(reason),
        };
        let window = band.window();
        let pixels = usize::from(window.width) * usize::from(window.height) * 4;
        // INVARIANT: the first height at a size stands. A renderer that kept
        // changing it could move the view and demand rasters without end.
        // A static document's title must agree even across different sizes.
        if page.window != window
            || page.pan.map(|position| position.requested) != band.viewport.left()
            || page.pan.is_some_and(|position| {
                position.limit > MAX_EXTENT
                    || self.right.is_some_and(|limit| limit != position.limit)
            })
            || page.rgba.len() != pixels
            || page.content_height > MAX_EXTENT
            || self
                .height
                .is_some_and(|height| height != page.content_height)
            || self
                .title
                .as_ref()
                .is_some_and(|title| title != &page.title)
        {
            return self.halt(Reason::Renderer);
        }
        self.right = page.pan.map(|position| position.limit);
        self.height = Some(page.content_height);
        self.clamp();
        if !self.wants(band) {
            return Arrival::Obsolete;
        }
        let title = std::mem::take(&mut page.title);
        self.title.get_or_insert_with(|| title.clone());
        let rgba = std::mem::take(&mut page.rgba);
        self.held.push(Held {
            operation,
            band,
            frame: page,
        });
        Arrival::Ready {
            frame: Frame {
                operation,
                band,
                rgba,
            },
            title,
        }
    }

    /// A crash usually repeats on the same bytes. Draw nothing more until
    /// the person reloads, rather than starting a child on every scroll.
    fn halt(&mut self, reason: Reason) -> Arrival {
        self.halted = true;
        Arrival::Failed(reason)
    }

    /// An untrusted reference under a point the person actually saw.
    /// A retained band can outlive its visibility while its successor
    /// paints. Recheck the selected row before accepting typed text.
    pub fn visible_target(&self, operation: u64, x: u16, y: u16) -> Option<&str> {
        let held = self.held.iter().find(|h| h.operation == operation)?;
        let row = held.band.offset + u32::from(y);
        if self.halted
            || held.band.viewport != self.viewport
            || !(self.scroll..self.scroll + u32::from(self.viewport.height())).contains(&row)
        {
            return None;
        }
        held.frame.hit_test(x, y)
    }

    pub fn link(&self, operation: u64, x: u16, y: u16) -> Option<&str> {
        let held = self.held.iter().find(|h| h.operation == operation)?;
        held.frame.hit_test(x, y)
    }
}
