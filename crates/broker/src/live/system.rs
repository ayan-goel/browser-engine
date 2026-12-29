//! Only the signed Network executable links the macOS certificate evaluator.
#![allow(unsafe_code)]

// The C side borrows these ranges for the duration of the call. Using
// explicit lengths keeps an embedded zero from shortening a DNS identity.
#[repr(C)]
struct Bytes {
    data: *const u8,
    len: usize,
}

impl From<&[u8]> for Bytes {
    fn from(value: &[u8]) -> Self {
        Self {
            data: value.as_ptr(),
            len: value.len(),
        }
    }
}

unsafe extern "C" {
    fn browser_system_anchor(
        name: Bytes,
        chain: *const Bytes,
        count: usize,
        output: *mut u8,
        capacity: usize,
    ) -> usize;
}

pub(super) fn evaluate(name: &str, chain: &[&[u8]]) -> Option<Vec<u8>> {
    // Bound individual certificates and path count before any platform
    // allocations. The TLS layer already enforces the flight byte budget.
    if !(1..=8).contains(&chain.len()) || chain.iter().any(|d| d.is_empty() || d.len() > 65535) {
        return None;
    }
    let inputs: Vec<Bytes> = chain.iter().copied().map(Bytes::from).collect();
    let mut root = vec![0; 65535];
    // SAFETY: All borrowed name and DER ranges outlive this synchronous
    // call. The output is distinct, initialized and writable to capacity.
    // The C verifier copies only a complete anchor and retains no pointers.
    let len = unsafe {
        browser_system_anchor(
            name.as_bytes().into(),
            inputs.as_ptr(),
            inputs.len(),
            root.as_mut_ptr(),
            root.len(),
        )
    };
    if len == 0 || len > root.len() {
        return None;
    }
    root.truncate(len);
    Some(root)
}
