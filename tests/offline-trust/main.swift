import Foundation
import Security

do {
    try controls()
    let historical = try evaluate("historical", host, instant)
    let mismatch = try evaluate("wrong-host", "wrong.invalid", instant)
    let late = try evaluate("expired", host, expired)
    // The SDK reports the most serious error. These are observed codes,
    // not proof that name or date alone caused either control to fail.
    guard historical == errSecVerifyActionFailed,
        mismatch == errSecVerifyActionFailed, late == errSecIncompleteCertRevocationCheck
    else { throw Failure.control }
    print("Reproduced three refusals. No positive status or CT evidence.")
} catch {
    print("Offline study stopped: \(error)")
    exit(1)
}
