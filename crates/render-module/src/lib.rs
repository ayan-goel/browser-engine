//! The import-free guest. Native builds compile only its allocator tests.
#[cfg(any(target_arch = "wasm32", test))]
mod allocator;
#[cfg(target_arch = "wasm32")]
mod guest;

// SAFETY: The module is single threaded and owns its whole linear memory.
#[cfg(target_arch = "wasm32")]
#[global_allocator]
static HEAP: allocator::Classes = allocator::Classes::new();
