use super::{MAX_URL, borrow};
use crate::{BrokerFailure, Received};
use resources::{MediaType, Url};

#[repr(C)]
pub struct Receipt {
    pub document: u64,
    pub operation: u64,
    pub status: u32,
    pub http_status: u16,
    pub media: u16,
    pub url: *const u8,
    pub url_length: usize,
    pub body: *const u8,
    pub body_length: usize,
    pub style_blocks: u8,
}

fn failure(receipt: &Receipt) -> BrokerFailure {
    match receipt.status {
        1 => BrokerFailure::Denied,
        2 => BrokerFailure::Dns,
        3 => BrokerFailure::Transport,
        4 => BrokerFailure::Protocol,
        5 => BrokerFailure::Certificate,
        6 => BrokerFailure::Status(receipt.http_status),
        7 => BrokerFailure::Policy,
        8 => BrokerFailure::Limit,
        9 => BrokerFailure::Timeout,
        _ => BrokerFailure::Lost,
    }
}

/// # Safety
/// Both buffers in the current receipt follow [`borrow`].
pub(super) unsafe fn decode(receipt: &Receipt) -> Result<Received, BrokerFailure> {
    // INVARIANT: only a successful HTML open can set document policy.
    // A malformed local failure cannot turn into permission to continue.
    let html = receipt.status == 0 && receipt.operation == 1 && receipt.media == 1;
    if receipt.style_blocks > 3 || (!html && receipt.style_blocks != 0) {
        Err(BrokerFailure::Lost)
    } else if html && receipt.body_length > protocol::PageRequest::MAX_HTML {
        // Refuse before copying a document the renderer cannot accept.
        Err(BrokerFailure::Limit)
    } else if receipt.status == 0 {
        // SAFETY: Both ranges stay valid through this call. Only copies of
        // them reach the tab.
        unsafe { received(receipt) }.ok_or(BrokerFailure::Lost)
    } else {
        Err(failure(receipt))
    }
}

/// # Safety
/// Both buffers in the receipt follow [`borrow`].
unsafe fn received(receipt: &Receipt) -> Option<Received> {
    // SAFETY: Forwarded unchanged from the caller's contract.
    let (url, body) = unsafe {
        (
            borrow(receipt.url, receipt.url_length, MAX_URL)?,
            borrow(receipt.body, receipt.body_length, resources::page::PACKET)?,
        )
    };
    let media = match receipt.media {
        1 => MediaType::Html,
        2 => MediaType::Css,
        3 => MediaType::Png,
        4 => MediaType::Jpeg,
        5 => MediaType::Gif,
        _ => return None,
    };
    Some(Received {
        final_url: Url::parse(std::str::from_utf8(url).ok()?).ok()?,
        media,
        body: body.to_vec(),
        style_blocks: receipt.style_blocks,
    })
}
