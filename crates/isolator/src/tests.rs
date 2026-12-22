use super::*;

#[test]
fn reject_declared_host_functions_before_instantiation() {
    // Minimal valid module with a single () -> () import. Even an unused
    // host function must fail policy rather than linker resolution.
    let module = b"\0asm\x01\0\0\0\x01\x04\x01\x60\0\0\x02\x07\x01\x01x\x01f\0\0";
    assert!(matches!(Machine::new(module, 1000), Err(Reject::Imports)));
}

#[test]
fn reject_guest_offset_overflow_and_surplus_before_copy() {
    assert_eq!(bounds(1, 32, 33).unwrap(), 1..33);
    assert!(bounds(0, 32, 33).is_err());
    assert!(bounds(usize::MAX, 32, 33).is_err());
    assert!(bounds(2, 32, 33).is_err());
    assert!(bounds(2, 31, 33).is_err());
    assert!(bounds(2, MAX_REPLY + 1, usize::MAX).is_err());
}

#[test]
fn malformed_modules_never_get_a_reply() {
    let result = Machine::new(b"not a module", 1).and_then(|m| m.process(1, [1, 2, 3], &[0; 32]));
    assert_eq!(result, Err(Reject::InvalidModule));
}
