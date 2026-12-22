//! The build host supplies one validated request and takes one bounded reply.
#![cfg(target_arch = "wasm32")]

use protocol::Operation;
use protocol::render::{self, Mode};
use std::cell::RefCell;

const MAX_PACKET: usize = 32 + (1 << 20);
const MAX_REPLY: usize = 32 + 4 + (16 << 20) + (64 << 10);

enum Slot {
    Empty,
    Input(Vec<u8>),
    Output(Vec<u8>),
    Retired,
}

thread_local! {
    // One private memory per instance. A rejected request is terminal too.
    static SLOT: RefCell<Slot> = const { RefCell::new(Slot::Empty) };
}

// SAFETY: This standalone module reserves these exports. Offsets refer
// exclusively to guest linear memory, never pointers in the host.
#[unsafe(no_mangle)]
pub extern "C" fn reserve(length: usize) -> usize {
    SLOT.with_borrow_mut(|slot| {
        if !matches!(slot, Slot::Empty) || !(32..=MAX_PACKET).contains(&length) {
            *slot = Slot::Retired;
            return 0;
        }
        let mut input = vec![0; length];
        let address = input.as_mut_ptr() as usize;
        *slot = Slot::Input(input);
        address
    })
}

// SAFETY: Only the expected module is linked. No caller-supplied address
// is dereferenced. The host validates the offset and length before copying.
#[unsafe(no_mangle)]
pub extern "C" fn run(mode: u32, tab: u64, document: u64, request: u64) -> u64 {
    SLOT.with_borrow_mut(|slot| {
        let Slot::Input(input) = std::mem::replace(slot, Slot::Retired) else {
            return 0;
        };
        let Ok(id) = Operation::new(tab, document, request) else {
            return 0;
        };
        let mode = match mode {
            1 => Mode::Layout,
            2 => Mode::Raster,
            3 => Mode::Sheets,
            4 => Mode::Images,
            _ => return 0,
        };
        let mut bytes = Vec::new();
        if render::serve(mode, id, input.as_slice(), &mut bytes).is_err() || bytes.len() > MAX_REPLY
        {
            return 0;
        }
        *slot = Slot::Output(bytes);
        let Slot::Output(output) = slot else {
            unreachable!()
        };
        ((output.as_ptr() as u64) << 32) | output.len() as u64
    })
}
