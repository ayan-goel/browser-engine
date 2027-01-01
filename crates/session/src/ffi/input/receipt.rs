use super::{MAX_URL, borrow};
use crate::load::BrokerRole;
use crate::{BrokerFailure, Received};
use resources::{MediaType, Subresource, Url, page};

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

fn failure(receipt: &Receipt, role: BrokerRole) -> BrokerFailure {
    // A local error advances the manifest. Only an empty, consistent
    // refusal can prove that the broker consumed this exact operation.
    if receipt.media != 0
        || receipt.url_length != 0
        || receipt.body_length != 0
        || receipt.style_blocks != 0
        || (receipt.status != 6 && receipt.http_status != 0)
    {
        return BrokerFailure::Lost;
    }
    match receipt.status {
        1 => BrokerFailure::Denied,
        2 if matches!(role, BrokerRole::Document) => BrokerFailure::Dns,
        3 => BrokerFailure::Transport,
        4 => BrokerFailure::Protocol,
        5 => BrokerFailure::Certificate,
        // The broker consumes success and followed redirects internally.
        6 => match receipt.http_status {
            301 | 302 | 303 | 307 | 308 => BrokerFailure::Lost,
            code @ 201..=599 => BrokerFailure::Status(code),
            _ => BrokerFailure::Lost,
        },
        7 => BrokerFailure::Policy,
        8 => BrokerFailure::Limit,
        9 => BrokerFailure::Timeout,
        _ => BrokerFailure::Lost,
    }
}

/// # Safety
/// Both buffers in the current receipt follow [`borrow`].
pub(super) unsafe fn decode(
    receipt: &Receipt,
    role: BrokerRole,
) -> Result<Received, BrokerFailure> {
    if receipt.status != 0 {
        return Err(failure(receipt, role));
    }
    // INVARIANT: Only the current HTML open can set policy. Reject a
    // mismatched role or impossible length before touching either range.
    if receipt.http_status != 0
        || receipt.style_blocks & !(page::SEARCH | page::INLINE) > 3
        || (receipt.style_blocks != 0 && !matches!(role, BrokerRole::Document))
    {
        return Err(BrokerFailure::Lost);
    }
    let media = match (role, receipt.media) {
        (BrokerRole::Document, 1) if receipt.body_length > page::HTML => {
            return Err(BrokerFailure::Limit);
        }
        (BrokerRole::Document, 1) => MediaType::Html,
        (BrokerRole::Fetch(Subresource::Style), 2) if receipt.body_length <= page::SHEET => {
            MediaType::Css
        }
        (BrokerRole::Fetch(Subresource::Image), 3) => MediaType::Png,
        (BrokerRole::Fetch(Subresource::Image), 4) => MediaType::Jpeg,
        (BrokerRole::Fetch(Subresource::Image), 5) => MediaType::Gif,
        (BrokerRole::Fetch(Subresource::Image), 6) => MediaType::Svg,
        (BrokerRole::Fetch(Subresource::Image), 7) => MediaType::Webp,
        (BrokerRole::Fetch(Subresource::Script | Subresource::Code), 8) => MediaType::Script,
        (BrokerRole::Fetch(Subresource::Data), 9) => MediaType::Json,
        (BrokerRole::Fetch(Subresource::Data), 10) => MediaType::Text,
        _ => return Err(BrokerFailure::Lost),
    };
    if receipt.body_length > page::PACKET {
        return Err(BrokerFailure::Lost);
    }
    // SAFETY: The caller keeps the URL readable through this call.
    let url =
        unsafe { borrow(receipt.url, receipt.url_length, MAX_URL) }.ok_or(BrokerFailure::Lost)?;
    let name = std::str::from_utf8(url).map_err(|_| BrokerFailure::Lost)?;
    let final_url = Url::parse(name).map_err(|_| BrokerFailure::Lost)?;
    // Only the broker's canonical key belongs on the pipe. Normalizing an
    // alternate spelling here could conceal a changed base or fragment.
    if final_url.document_key() != name {
        return Err(BrokerFailure::Lost);
    }
    // SAFETY: The caller keeps the body readable until the copy finishes.
    let body = unsafe { borrow(receipt.body, receipt.body_length, page::PACKET) }
        .ok_or(BrokerFailure::Lost)?;
    Ok(Received {
        final_url,
        media,
        body: body.to_vec(),
        style_blocks: receipt.style_blocks,
    })
}
