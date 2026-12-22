import Foundation

// Fixed test-only fault injection. No document or user action selects it.
// The reply carries the frame, a per-process identity, the process ID and the
// errno of each access attempt. A refused request has no frame or attempts.
@objc protocol RenderService {
    func render(_ packet: Data, operation: UInt64, root: String, port: UInt16, interrupt: Bool,
                reply: @escaping (Data, String, Int32, [Int32]) -> Void)
    func retire()
}
