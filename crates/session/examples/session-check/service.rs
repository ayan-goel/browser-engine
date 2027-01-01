use super::shell::{TAB, Taken};
use broker::ipc::Error;
use protocol::{Operation, PageFrame, PageRequest, PageScan, Phase, Window};
use resources::{Delivery, MediaType};
use session::ffi::{Receipt, Session, session_broker};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// One disposable process per call. Its fuel limit ends a runaway guest.
pub fn render(renderer: &Path, effect: &Taken) -> Option<Vec<u8>> {
    let mode = ["", "--page-sheets", "--page-images", "--page"][usize::from(effect.record.mode)];
    let ids = [TAB, effect.record.document, effect.record.operation];
    // The caller sizes the reply from the effect, without reading untrusted
    // bytes. Check this independent view against the complete outgoing packet.
    let id = Operation::new(ids[0], ids[1], ids[2]).unwrap();
    let bytes = effect.data.as_slice();
    let window = Window {
        width: effect.record.width,
        height: effect.record.height,
        offset: effect.record.offset,
    };
    let limit = match effect.record.mode {
        1 | 2 => {
            let phase = if effect.record.mode == 1 {
                Phase::Sheets
            } else {
                Phase::Images
            };
            assert_eq!(
                PageScan::read(bytes, id, phase).unwrap().request.window,
                window
            );
            32 + 64 * (2 + 256)
        }
        3 => {
            assert_eq!(PageRequest::read(bytes, id).unwrap().window, window);
            PageFrame::max_reply(window).unwrap()
        }
        _ => panic!("bad renderer mode"),
    };
    let mut child = Command::new(renderer)
        .args(ids.map(|id| id.to_string()))
        .arg(mode)
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // The child reads its whole request before it writes anything.
    child.stdin.take().unwrap().write_all(&effect.data).unwrap();
    // Stop one byte past the limit so a valid prefix never hides an overflow.
    let mut reply = vec![];
    child
        .stdout
        .take()
        .unwrap()
        .take(limit as u64 + 1)
        .read_to_end(&mut reply)
        .unwrap();
    let status = child.wait().unwrap();
    (status.success() && reply.len() <= limit).then_some(reply)
}

/// # Safety
/// The caller owns a live session exclusively for this call.
pub(super) unsafe fn receipt(
    session: *mut Session,
    effect: &Taken,
    result: Result<Delivery, Error>,
    style_blocks: u8,
) -> i32 {
    let (status, http_status) = match &result {
        Ok(_) => (0, 0),
        Err(Error::Denied) => (1, 0),
        Err(Error::Dns) => (2, 0),
        Err(Error::Transport) => (3, 0),
        Err(Error::Protocol) => (4, 0),
        Err(Error::Certificate) => (5, 0),
        Err(Error::Missing) => (6, 404),
        Err(Error::HttpStatus(code)) => (6, *code),
        Err(Error::Policy) => (7, 0),
        Err(Error::Limit) => (8, 0),
        Err(Error::Timeout) => (9, 0),
        Err(_) => (10, 0),
    };
    let delivery = result.ok();
    let media = delivery.as_ref().map_or(0, |d| match d.media {
        MediaType::Html => 1,
        MediaType::Css => 2,
        MediaType::Png => 3,
        MediaType::Jpeg => 4,
        MediaType::Gif => 5,
        MediaType::Svg => 6,
        MediaType::Webp => 7,
        MediaType::Script => 8,
        MediaType::Json => 9,
        MediaType::Text => 10,
    });
    if let Some(delivery) = &delivery {
        let ids = [delivery.tab, delivery.document, delivery.sequence];
        // The session's own count must match the broker's wire sequence.
        assert_eq!(ids, [TAB, effect.record.document, effect.record.operation]);
    }
    let url = delivery.as_ref().map_or("", |d| d.final_url.as_str());
    let body = delivery.as_ref().map_or(&[][..], |d| &d.body);
    let receipt = Receipt {
        document: effect.record.document,
        operation: effect.record.operation,
        status,
        http_status,
        media,
        style_blocks,
        url: url.as_ptr(),
        url_length: url.len(),
        body: body.as_ptr(),
        body_length: body.len(),
    };
    // SAFETY: One owner. The receipt and both buffers outlive the call.
    unsafe { session_broker(session, &receipt) }
}
