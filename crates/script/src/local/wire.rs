//! Fixed little-endian headers. The Swift host mirrors both layouts.
pub const REQUEST: usize = 40;
pub const REPLY: usize = 32;
pub const MAX_TEXT: usize = 256 * 1024;
const MAX_TYPED: usize = 64;
const MAX_AXIS: u16 = 2048;
pub const MAX_OFFSET: u32 = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Open,
    View,
    Click,
    Type,
    Erase,
    Turn,
}

/// Every request restates the whole view, so no reply depends on a
/// message that the host dropped or merged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Request {
    pub document: u32,
    pub operation: u32,
    pub action: Action,
    /// Device pixels per CSS pixel.
    pub scale: u8,
    pub length: usize,
    /// Device pixels.
    pub width: u16,
    pub height: u16,
    /// CSS pixels, as are both click coordinates.
    pub scroll: u32,
    pub x: u16,
    pub y: u16,
    /// Milliseconds since this run opened.
    pub clock: u32,
}

impl Request {
    pub fn decode(bytes: &[u8; REQUEST]) -> Option<Self> {
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let half = |at: usize| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
        let action = match bytes[12] {
            1 => Action::Open,
            2 => Action::View,
            3 => Action::Click,
            4 => Action::Type,
            5 => Action::Erase,
            6 => Action::Turn,
            _ => return None,
        };
        let request = Self {
            document: word(4),
            operation: word(8),
            action,
            scale: bytes[13],
            length: word(16) as usize,
            width: half(20),
            height: half(22),
            scroll: word(24),
            x: half(28),
            y: half(30),
            clock: word(32),
        };
        let lengths = match action {
            Action::Open => 1..=MAX_TEXT,
            Action::Type => 1..=MAX_TYPED,
            _ => 0..=0,
        };
        let axis = 1..=MAX_AXIS;
        let point = action == Action::Click || (request.x, request.y) == (0, 0);
        (&bytes[..4] == b"BLP1"
            && bytes[14..16] == [0; 2]
            && word(36) == 0
            && request.document != 0
            && request.operation != 0
            && (1..=3).contains(&request.scale)
            && lengths.contains(&request.length)
            && axis.contains(&request.width)
            && axis.contains(&request.height)
            && request.scroll <= MAX_OFFSET
            && point)
            .then_some(request)
    }
}

/// Numbers and flags only. Nothing here can name a file or ask for one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reply {
    pub document: u32,
    pub operation: u32,
    pub painted: bool,
    /// A text field in the page takes the next typed characters.
    pub editing: bool,
    /// Ordinary script errors during this operation.
    pub errors: u16,
    pub width: u16,
    pub height: u16,
    /// CSS pixels.
    pub content: u32,
    pub wait: Option<u32>,
}

impl Reply {
    pub fn ready(document: u32) -> Self {
        Self {
            document,
            operation: 0,
            painted: false,
            editing: false,
            errors: 0,
            width: 0,
            height: 0,
            content: 0,
            wait: None,
        }
    }

    pub fn encode(self) -> [u8; REPLY] {
        let mut bytes = [0; REPLY];
        let pixels = usize::from(self.width) * usize::from(self.height) * 4;
        let length = if self.painted { pixels as u32 } else { 0 };
        let flags = u8::from(self.painted) | u8::from(self.editing) << 1;
        bytes[..4].copy_from_slice(b"BLR1");
        bytes[4..8].copy_from_slice(&self.document.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.operation.to_le_bytes());
        bytes[12] = flags;
        bytes[14..16].copy_from_slice(&self.errors.to_le_bytes());
        bytes[16..20].copy_from_slice(&length.to_le_bytes());
        bytes[20..22].copy_from_slice(&self.width.to_le_bytes());
        bytes[22..24].copy_from_slice(&self.height.to_le_bytes());
        bytes[24..28].copy_from_slice(&self.content.to_le_bytes());
        bytes[28..].copy_from_slice(&self.wait.unwrap_or(u32::MAX).to_le_bytes());
        bytes
    }
}
