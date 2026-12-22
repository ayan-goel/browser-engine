//! Signed development harness only. Never accept a pointer through IPC.
#![allow(unsafe_code)]
use std::slice;

/// # Safety
/// The Swift service provides disjoint initialized byte slices, valid and
/// exclusively borrowed for this call. No returned value outlives its owner.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn render_fixture(
    id: u64,
    data: *const u8,
    count: usize,
    out: *mut u8,
    capacity: usize,
) -> usize {
    if data.is_null()
        || out.is_null()
        || !(38..=4096).contains(&count)
        || capacity != 36 + 320 * 240 * 4 + 65536
    {
        return 0;
    }

    // SAFETY: The slices are bounded above. The Swift caller controls both
    // allocations. The document contributes only the input byte values.
    let (input, dest) = unsafe {
        (
            slice::from_raw_parts(data, count),
            slice::from_raw_parts_mut(out, capacity),
        )
    };
    if input[32..36] != [64, 1, 240, 0] {
        return 0;
    }
    // Accept no native fallback. The linear-memory reply is copied only
    // after checking both the guest bounds and the caller's smaller cap.
    let Ok(reply) = crate::serve(2, [1, id, id], input) else {
        return 0;
    };
    // A typed failure is a complete v2 message too. Only a frame may
    // arm the simulated loss after paint or touch the caller's buffer.
    if !reply.starts_with(b"BE\x02\x02") || reply.len() < 36 + 320 * 240 * 4 {
        return 0;
    }
    let Some(target) = dest.get_mut(..reply.len()) else {
        return 0;
    };
    target.copy_from_slice(&reply);
    reply.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::{Operation, RasterFrame, RasterRequest};

    #[test]
    fn guest_failure_never_writes_a_frame() {
        let id = Operation::new(1, 3, 3).unwrap();
        let req = RasterRequest {
            width: 320,
            height: 240,
            // Exceed the parser depth budget without exceeding the XPC cap.
            html: b"<div>".repeat(300),
            resources: Default::default(),
        };
        let mut bytes = vec![];
        req.write(&mut bytes, id).unwrap();
        let mut out = vec![0xaa; 36 + 320 * 240 * 4 + 65536];
        // SAFETY: Both vectors are distinct and remain live throughout the borrow.
        let count =
            unsafe { render_fixture(3, bytes.as_ptr(), bytes.len(), out.as_mut_ptr(), out.len()) };
        assert_eq!(count, 0);
        assert!(out.iter().all(|&byte| byte == 0xaa));
    }

    #[test]
    fn mismatched_or_truncated_requests_cannot_return_a_frame() {
        let id = Operation::new(1, 3, 3).unwrap();
        let req = RasterRequest {
            width: 320,
            height: 240,
            html: b"<p>hello".to_vec(),
            resources: Default::default(),
        };
        let mut bytes = vec![];
        req.write(&mut bytes, id).unwrap();
        let mut out = vec![0; 36 + 320 * 240 * 4 + 65536];
        // SAFETY: Distinct owned vectors stay live during all three calls.
        unsafe {
            assert_eq!(
                render_fixture(4, bytes.as_ptr(), bytes.len(), out.as_mut_ptr(), out.len()),
                0
            );
            assert_eq!(
                render_fixture(
                    3,
                    bytes.as_ptr(),
                    bytes.len() - 1,
                    out.as_mut_ptr(),
                    out.len()
                ),
                0
            );
            let n = render_fixture(3, bytes.as_ptr(), bytes.len(), out.as_mut_ptr(), out.len());
            let frame = RasterFrame::read(&out[..n], id, 320, 240).unwrap();
            assert!(frame.rgba.contains(&0));
        }
    }
}
