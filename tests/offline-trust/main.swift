import Foundation
import Security

do {
    try controls()
    let historical = try evaluate("historical", host, instant)
    let mismatch = try evaluate("wrong-host", "wrong.invalid", instant)
    let late = try evaluate("expired", host, expired)
    guard observedRefusals(historical, mismatch, late) else { throw Failure.control }
    print("Reproduced three refusals. No positive status or CT evidence.")
} catch {
    print("Offline study stopped: \(error)")
    exit(1)
}
