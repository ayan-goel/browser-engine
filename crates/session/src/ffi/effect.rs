use super::Session;
use crate::{Effect, Frame, Reason, View, wire};
use protocol::Window;
use resources::Subresource;

/// Fixed-size view of one effect. Lengths describe what `session_copy`
/// returns until the next event or `session_next`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Record {
    pub document: u64,
    pub operation: u64,
    pub retry: u64,
    pub kind: u32,
    pub reason: u32,
    pub offset: u32,
    pub scroll: u32,
    pub content_height: u32,
    pub text_length: u32,
    pub title_length: u32,
    pub data_length: u32,
    pub width: u16,
    pub height: u16,
    pub http_status: u16,
    pub role: u8,
    pub mode: u8,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub left: u32,
}

#[derive(Default)]
pub(super) struct Current {
    text: String,
    title: String,
    data: Vec<u8>,
}

fn reason(reason: Reason) -> (u32, u16) {
    let code = match reason {
        Reason::Address => 1,
        Reason::Dns => 2,
        Reason::Connection => 3,
        Reason::Certificate => 4,
        Reason::Status(status) => return (5, status),
        Reason::Unsupported => 6,
        Reason::TooLarge => 7,
        Reason::Renderer | Reason::Garbled => 8,
        Reason::TimedOut => 9,
        Reason::Unavailable => 10,
    };
    (code, 0)
}

impl Record {
    fn view(&mut self, view: View) {
        self.scroll = view.scroll;
        self.content_height = view.height;
    }

    fn window(&mut self, window: Window) {
        self.offset = window.offset;
        self.width = window.width;
        self.height = window.height;
    }

    fn frame(&mut self, frame: Frame) -> Vec<u8> {
        self.operation = frame.operation;
        self.window(frame.band.window());
        frame.rgba
    }
}

fn describe(effect: Effect, packet: Vec<u8>) -> (Record, Current) {
    let mut record = Record::default();
    let mut current = Current {
        data: packet,
        ..Current::default()
    };
    match effect {
        Effect::Open { ticket, url } => {
            record.kind = 1;
            (record.document, record.operation) = (ticket.document, ticket.operation);
            // INVARIANT: a fragment never leaves the app.
            current.text = url.document_key().to_owned();
        }
        Effect::Scan {
            ticket,
            phase,
            packet,
        } => {
            record.kind = 2;
            (record.document, record.operation) = (ticket.document, ticket.operation);
            record.mode = wire::scan_mode(phase);
            // The caller must bound a reply from the request it sent,
            // even when the viewport changes during discovery.
            record.window(packet.request().window);
        }
        // To the shell this is one more renderer call with a bounded reply.
        Effect::Script { ticket, request } => {
            record.kind = 2;
            (record.document, record.operation) = (ticket.document, ticket.operation);
            record.mode = wire::SCRIPT_MODE;
            (record.width, record.height) = (request.width, request.height);
        }
        Effect::Fetch {
            ticket,
            role,
            mut name,
            later,
        } => {
            record.kind = 3;
            (record.document, record.operation) = (ticket.document, ticket.operation);
            record.role = match role {
                Subresource::Style => 1,
                Subresource::Image => 2,
                Subresource::Script => 3,
                Subresource::Code => 4,
                Subresource::Data => 5,
            };
            for later in later {
                // What does not fit is only asked for later.
                if name.len() + 1 + later.len() <= super::input::MAX_URL {
                    name.push('\n');
                    name.push_str(&later);
                }
            }
            current.text = name;
        }
        Effect::Raster { ticket, band, .. } => {
            record.kind = 4;
            (record.document, record.operation) = (ticket.document, ticket.operation);
            record.mode = wire::raster_mode(band);
            record.left = band.viewport.left().unwrap_or(0);
            record.window(band.window());
        }
        Effect::Commit {
            document,
            url,
            title,
            view,
            frame,
        } => {
            record.kind = 5;
            record.document = document;
            record.view(view);
            current.data = record.frame(frame);
            current.text = url.as_str().to_owned();
            current.title = title;
        }
        Effect::Show {
            document,
            view,
            frame,
        } => {
            record.kind = 6;
            record.document = document;
            record.view(view);
            current.data = record.frame(frame);
        }
        Effect::Discard {
            document,
            operation,
        } => {
            record.kind = 7;
            (record.document, record.operation) = (document, operation);
        }
        Effect::Move {
            document,
            url,
            view,
        } => {
            record.kind = 8;
            record.document = document;
            record.view(view);
            current.text = url.as_str().to_owned();
        }
        Effect::Omit {
            document,
            name,
            reason: why,
        } => {
            record.kind = 9;
            record.document = document;
            (record.reason, record.http_status) = reason(why);
            current.text = name;
        }
        Effect::Cancel { document } => {
            record.kind = 10;
            record.document = document;
        }
        Effect::Fail {
            document,
            reason: why,
            destination,
            retry,
        } => {
            record.kind = 11;
            record.document = document.unwrap_or(0);
            record.retry = retry.unwrap_or(0);
            (record.reason, record.http_status) = reason(why);
            current.text = destination.unwrap_or_default();
        }
    }
    // Every string is at most 8 KiB and the largest buffer is one frame.
    record.text_length = current.text.len() as u32;
    record.title_length = current.title.len() as u32;
    record.data_length = current.data.len() as u32;
    (record, current)
}

/// Take the next effect. False clears nothing and means none are waiting.
///
/// # Safety
/// The session is null or live and exclusively borrowed. The output is null
/// or a separate writable record.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_next(session: *mut Session, output: *mut Record) -> bool {
    if output.is_null() {
        return false;
    }
    // SAFETY: The caller holds the only reference for this call.
    let Some(session) = (unsafe { session.as_mut() }) else {
        return false;
    };
    let Some((effect, packet)) = session.queue.pop_front() else {
        return false;
    };
    let (mut record, current) = describe(effect, packet);
    record.can_go_back = session.tab.can_go_back();
    record.can_go_forward = session.tab.can_go_forward();
    session.current = Some(current);
    // SAFETY: Checked for null above. The write needs no initialized value.
    unsafe { output.write(record) };
    true
}

/// Copy one part of the current effect. Returns its length, or zero without
/// writing anything when the part is empty or does not fit.
///
/// # Safety
/// The session is null or live. The output has `capacity` writable bytes
/// that do not overlap the session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_copy(
    session: *const Session,
    part: u32,
    output: *mut u8,
    capacity: usize,
) -> usize {
    // SAFETY: The caller keeps the session live and unmodified.
    let Some(current) = (unsafe { session.as_ref() }).and_then(|s| s.current.as_ref()) else {
        return 0;
    };
    let bytes = match part {
        1 => current.text.as_bytes(),
        2 => current.title.as_bytes(),
        3 => current.data.as_slice(),
        _ => return 0,
    };
    if bytes.is_empty() || output.is_null() || bytes.len() > capacity {
        return 0;
    }
    // SAFETY: The whole part fits the caller's separate allocation.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), output, bytes.len()) };
    bytes.len()
}
