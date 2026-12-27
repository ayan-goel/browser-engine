use super::{Binding, Broker, Destination, HEADER, InlineScripts, RequestId, View};
use std::io::Read;
use std::process::ExitStatus;
use std::sync::{Arc, Weak};

// Consume the reply once. A partial read, surplus byte or late exit
// cannot leave an object that the owner can try to publish later.
pub struct Awaiting {
    pub(super) target: Weak<View>,
    pub(super) request: RequestId,
    pub(super) binding: Binding,
}

pub struct PendingFrame {
    target: Weak<View>,
    request: RequestId,
    pixels: Vec<u8>,
}

impl Awaiting {
    pub fn read(self, input: impl Read) -> Option<PendingFrame> {
        self.read_while(input, |_| true)
    }

    pub fn read_while(
        self,
        mut input: impl Read,
        mut active: impl FnMut(usize) -> bool,
    ) -> Option<PendingFrame> {
        // Losing the host view cancels the transfer even if the pipe
        // stays open and its independent deadline has not elapsed.
        let mut active = |count| active(count) && self.target.strong_count() != 0;
        let mut header = [0; HEADER];
        fill(&mut input, &mut header, 0, &mut active)?;
        // Never allocate a surface from a stale or unverified header.
        if header != self.binding.frame_header() || !active(HEADER) {
            return None;
        }
        let mut pixels = vec![0; self.binding.pixel_bytes()];
        fill(&mut input, &mut pixels, HEADER, &mut active)?;
        // EOF can block after the last pixel. Check the operation again
        // before creating anything that can later release the surface.
        let total = HEADER + pixels.len();
        if !active(total) || input.read(&mut [0]).ok()? != 0 || !active(total) {
            return None;
        }
        Some(PendingFrame {
            target: self.target,
            request: self.request,
            pixels,
        })
    }
}

fn fill(
    input: &mut impl Read,
    bytes: &mut [u8],
    mut count: usize,
    active: &mut impl FnMut(usize) -> bool,
) -> Option<()> {
    // One check per 64 KiB at most, or sooner on a short read. This
    // costs 256 checks on a full 16 MiB frame even with a fast reader.
    for mut chunk in bytes.chunks_mut(64 * 1024) {
        while !chunk.is_empty() {
            if !active(count) {
                return None;
            }
            let n = input.read(chunk).ok()?;
            if n == 0 || n > chunk.len() {
                return None;
            }
            count += n;
            chunk = &mut chunk[n..];
        }
    }
    Some(())
}

impl PendingFrame {
    pub fn release(
        self,
        broker: &Broker,
        target: Destination,
        status: ExitStatus,
    ) -> Option<Vec<u8>> {
        // INVARIANT: the owner must reap this frame's child. A complete
        // frame can precede a failed exit or a navigation in another tab.
        // A numeric view can recur after a resize. The original weak
        // reference reserves its allocation until the frame is consumed.
        if !self.target.ptr_eq(&Arc::downgrade(&target.0)) {
            return None;
        }
        let policy = broker.inline_script_policy(self.request.document()).ok()?;
        (status.success() && policy == InlineScripts::Candidate).then_some(self.pixels)
    }
}
