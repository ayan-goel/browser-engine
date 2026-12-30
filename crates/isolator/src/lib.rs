//! Trusted interpreter host for a fixed Rust document module. No page-supplied
//! module bytes, external imports, native rendering or second attempt.
#![deny(unsafe_code)]
#![cfg(any(test, feature = "embedded"))]

use std::ops::Range;
use wasmi::{
    Config, Engine, Linker, Memory, Module, Store, StoreLimits, StoreLimitsBuilder, TypedFunc,
};

#[cfg(test)]
mod tests;

/// The largest public page packet and frame, each with its header.
pub const MAX_REQUEST: usize = (14 << 20) + 32;
const MAX_REPLY: usize = (16 << 20) + (512 << 10) + 558;
const MEMORY: usize = 192 << 20;
#[cfg(feature = "embedded")]
const FUEL: u64 = 6_000_000_000;
#[cfg(feature = "embedded")]
const MODULE: &[u8] = include_bytes!(env!("BROWSER_RENDER_MODULE"));

#[derive(Debug, PartialEq, Eq)]
pub enum Reject {
    InvalidModule,
    Imports,
    Memory,
    Request,
    Output,
    Trap,
}

fn bounds(offset: usize, len: usize, size: usize) -> Result<Range<usize>, Reject> {
    // INVARIANT: Validate the entire slice before allocating or indexing
    // native memory. A guest can return arbitrary 32-bit halves.
    if offset == 0 || !(32..=MAX_REPLY).contains(&len) {
        return Err(Reject::Output);
    }
    let end = offset
        .checked_add(len)
        .filter(|end| *end <= size)
        .ok_or(Reject::Output)?;
    Ok(offset..end)
}

type Guest = TypedFunc<(u32, u64, u64, u64), u64>;

struct Machine {
    store: Store<StoreLimits>,
    memory: Memory,
    reserve: TypedFunc<u32, u32>,
    run: Guest,
}

impl Machine {
    fn new(bytes: &[u8], fuel: u64) -> Result<Self, Reject> {
        let mut config = Config::default();
        config
            .consume_fuel(true)
            .wasm_multi_memory(false)
            .set_max_recursion_depth(1024)
            .set_max_stack_height(1 << 20);
        let engine = Engine::new(&config);
        let module = Module::new(&engine, bytes).map_err(|_| Reject::InvalidModule)?;
        // Reject even unused imports. The linker remains empty, including
        // clocks, callbacks, files, sockets, environment and WASI.
        if module.imports().next().is_some() {
            return Err(Reject::Imports);
        }
        let limits = StoreLimitsBuilder::new()
            .instances(1)
            .memories(1)
            .tables(1)
            .table_elements(4096)
            .memory_size(MEMORY)
            .trap_on_grow_failure(true)
            .build();
        let mut store = Store::new(&engine, limits);
        store.limiter(|state| state);
        store.set_fuel(fuel).map_err(|_| Reject::Trap)?;
        let instance = Linker::new(&engine)
            .instantiate_and_start(&mut store, &module)
            .map_err(|_| Reject::InvalidModule)?;
        let memory = instance
            .get_memory(&store, "memory")
            .ok_or(Reject::Memory)?;
        if memory.ty(&store).maximum() != Some((MEMORY / 65536) as u64) {
            return Err(Reject::Memory);
        }
        let reserve = instance
            .get_typed_func(&store, "reserve")
            .map_err(|_| Reject::InvalidModule)?;
        let run = instance
            .get_typed_func(&store, "run")
            .map_err(|_| Reject::InvalidModule)?;
        Ok(Self {
            store,
            memory,
            reserve,
            run,
        })
    }

    fn supply(&mut self, bytes: &[u8]) -> Result<(), Reject> {
        if !(32..=MAX_REQUEST).contains(&bytes.len()) {
            return Err(Reject::Request);
        }
        let ptr = self
            .reserve
            .call(&mut self.store, bytes.len() as u32)
            .map_err(|_| Reject::Trap)?;
        if ptr == 0 {
            return Err(Reject::Memory);
        }
        self.memory
            .write(&mut self.store, ptr as usize, bytes)
            .map_err(|_| Reject::Memory)?;
        Ok(())
    }

    fn process(
        mut self,
        mode: u32,
        [tab, document, request]: [u64; 3],
        bytes: &[u8],
    ) -> Result<Vec<u8>, Reject> {
        self.supply(bytes)?;
        let reply = self
            .run
            .call(&mut self.store, (mode, tab, document, request));
        // Measure the ordinary cutoff even when no frame survives. Only the
        // standalone study writes diagnostics. Never emit input or labels.
        #[cfg(feature = "cost-probe")]
        {
            let fuel = FUEL - self.store.get_fuel().map_err(|_| Reject::Trap)?;
            let memory = self.memory.data_size(&self.store);
            let exhausted = reply
                .as_ref()
                .is_err_and(|e| e.as_trap_code() == Some(wasmi::TrapCode::OutOfFuel));
            eprintln!("{fuel} {memory} {exhausted}");
        }
        let reply = reply.map_err(|_| Reject::Trap)?;
        let start = (reply >> 32) as usize;
        let len = reply as u32 as usize;
        let range = bounds(start, len, self.memory.data_size(&self.store))?;
        // Only this copy survives the instance. The trusted caller must
        // still decode and check the operation and output geometry.
        Ok(self.memory.data(&self.store)[range].to_vec())
    }
}

#[cfg(feature = "embedded")]
pub fn serve(mode: u32, ids: [u64; 3], bytes: &[u8]) -> Result<Vec<u8>, Reject> {
    // Fuel also bounds pure computation between parent watchdog samples.
    // It is independent of the operating system's CPU and wall deadlines.
    Machine::new(MODULE, FUEL)?.process(mode, ids, bytes)
}

#[cfg(feature = "denial-probe")]
mod probe;
#[cfg(feature = "denial-probe")]
pub use probe::verify;
#[cfg(all(feature = "denial-probe", target_os = "macos"))]
pub use probe::verify_launcher;

#[cfg(feature = "host-probe")]
mod host_probe;

#[cfg(feature = "paint-checkpoint")]
mod checkpoint;
#[cfg(feature = "paint-checkpoint")]
pub use checkpoint::{PausedPaint, pause_page, pause_paint};
