//! Fixed messages between a test host and one compiled document. This file
//! uses only std so the portable tests and the Mac test share one decoder.

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 100;
pub const FRAME: usize = WIDTH * HEIGHT * 4;
pub const HEADER: usize = 16;
const MAGIC: [u8; 4] = *b"BSS1";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Open = 1,
    /// Run the one input compiled into the fixture. Carries no coordinates,
    /// text or script, so a request can never describe page input.
    Input,
    /// Run at most one timer task with its promise jobs.
    Turn,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Request {
    pub document: u32,
    pub operation: u32,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// A compiled callback is still on the stack for this operation.
    Running = 1,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reply {
    pub document: u32,
    pub operation: u32,
    pub phase: Phase,
    pub ran: bool,
    pub painted: bool,
    /// Counts only. Never extend this record with a URL or a body.
    pub submissions: u8,
    pub reads: u8,
}

fn numbers(bytes: &[u8; HEADER]) -> Option<(u32, u32)> {
    if bytes[..4] != MAGIC {
        return None;
    }
    let document = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let operation = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    (document != 0 && operation != 0).then_some((document, operation))
}

fn header(document: u32, operation: u32, tail: [u8; 4]) -> [u8; HEADER] {
    let mut bytes = [0; HEADER];
    bytes[..4].copy_from_slice(&MAGIC);
    bytes[4..8].copy_from_slice(&document.to_le_bytes());
    bytes[8..12].copy_from_slice(&operation.to_le_bytes());
    bytes[12..].copy_from_slice(&tail);
    bytes
}

impl Request {
    pub fn encode(self) -> [u8; HEADER] {
        header(self.document, self.operation, [self.action as u8, 0, 0, 0])
    }

    pub fn decode(bytes: &[u8; HEADER]) -> Option<Self> {
        let (document, operation) = numbers(bytes)?;
        let action = match bytes[12..] {
            [1, 0, 0, 0] => Action::Open,
            [2, 0, 0, 0] => Action::Input,
            [3, 0, 0, 0] => Action::Turn,
            _ => return None,
        };
        Some(Self {
            document,
            operation,
            action,
        })
    }
}

impl Reply {
    pub fn encode(self) -> [u8; HEADER] {
        let flags = u8::from(self.ran) | u8::from(self.painted) << 1;
        header(
            self.document,
            self.operation,
            [self.phase as u8, flags, self.submissions, self.reads],
        )
    }

    /// Validate before the host allocates. The only possible payload is one
    /// complete frame, so no length field crosses the pipe.
    pub fn decode(bytes: &[u8; HEADER]) -> Option<Self> {
        let (document, operation) = numbers(bytes)?;
        let [phase, flags, submissions, reads] = bytes[12..].try_into().unwrap();
        let phase = match (phase, flags) {
            (1, 0) => Phase::Running,
            (2, 0..=3) => Phase::Done,
            _ => return None,
        };
        Some(Self {
            document,
            operation,
            phase,
            ran: flags & 1 != 0,
            painted: flags & 2 != 0,
            submissions,
            reads,
        })
    }

    pub fn payload(self) -> usize {
        if self.painted { FRAME } else { 0 }
    }
}
