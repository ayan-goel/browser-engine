//! The build host supplies one validated request and takes one bounded reply.

use protocol::Operation;
use protocol::render::{self, Mode};
use std::cell::RefCell;

const MAX_PACKET: usize = 32 + (14 << 20);
// The v4 frame prefix is the largest. Older readers keep their own ceilings.
const MAX_REPLY: usize = 32 + 14 + 512 + (16 << 20) + (512 << 10);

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
        #[cfg(feature = "denial-probe")]
        if mode == 5 {
            return denials(&input);
        }
        let Ok(id) = Operation::new(tab, document, request) else {
            return 0;
        };
        let mode = match mode {
            1 => Mode::Layout,
            2 => Mode::Raster,
            3 => Mode::Sheets,
            4 => Mode::Images,
            // Mode 5 belongs to the denial probe build alone.
            6 => Mode::PageSheets,
            7 => Mode::PageImages,
            8 => Mode::Page,
            9 => Mode::PageScaled,
            10 => Mode::PagePanned,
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

#[cfg(feature = "denial-probe")]
fn denials(bytes: &[u8]) -> u64 {
    use std::fs::{self, File};
    use std::net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream};
    fn denied<T>(result: std::io::Result<T>) -> u64 {
        u64::from(matches!(result,Err(error) if error.kind()==std::io::ErrorKind::Unsupported))
    }
    let Ok(name) = std::str::from_utf8(bytes) else {
        return 0;
    };
    let path = std::path::Path::new(name);
    let Some(dir) = path.parent() else {
        return 0;
    };
    // These are Rust's unsupported wasm32-unknown-unknown stubs. Even
    // this negative-control build is rejected if it imports any host API.
    denied(fs::metadata(path))
        | (denied(File::open(path)) << 1)
        | (denied(File::options().write(true).open(path)) << 2)
        | (denied(File::create_new(path.with_extension("second"))) << 3)
        | (denied(fs::read_dir(dir)) << 4)
        | (denied(TcpStream::connect(SocketAddrV4::new(
            Ipv4Addr::LOCALHOST,
            1,
        ))) << 5)
        | (denied(TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0))) << 6)
}
